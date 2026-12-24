//! Turning what a script yielded into a [`Request`], refusing anything malformed.

use super::{
    AbilityField, Affliction, Choice, CombatStat, Held, Keys, MAX_AMOUNT, MAX_OPTIONS, MAX_TEXT,
    MAX_WAIT_TICKS, Request, StrikeKind, Var,
};
use mlua::{MultiValue, Table, Value};
use shared::inventory::MAX_STACK;
use shared::stats::StatId;

/// The widest a blow being wound up may be, in tiles each way of the one it is at.
const MOST_REACH: u32 = 5;

fn text(value: Option<Value>) -> Result<String, String> {
    match value {
        Some(Value::String(s)) => Ok(s.to_string_lossy()),
        Some(Value::Integer(n)) => Ok(n.to_string()),
        Some(Value::Number(n)) => Ok(n.to_string()),
        other => Err(format!("expected text, got {}", kind(other.as_ref()))),
    }
}

/// Text that is shown to a player.
fn shown(value: Option<Value>) -> Result<String, String> {
    let text = text(value)?;
    if text.chars().count() > MAX_TEXT {
        return Err(format!("more than {MAX_TEXT} characters of text"));
    }
    Ok(text)
}

/// An option: plain text, or `{ text = ..., locked = reason }`.
fn choice(value: Value) -> Result<Choice, String> {
    let Value::Table(table) = value else {
        return Ok(Choice {
            text: shown(Some(value))?,
            locked: None,
        });
    };
    for pair in table.pairs::<Value, Value>() {
        let key = text(Some(pair.map_err(|e| e.to_string())?.0))?;
        if key != "text" && key != "locked" {
            return Err(format!("an option has no {key:?}"));
        }
    }
    let get = |name| table.get::<Value>(name).map_err(|e| e.to_string());
    let locked = match get("locked")? {
        Value::Nil => None,
        why => match shown(Some(why))? {
            // An empty reason would read as an open option on the client.
            why if why.is_empty() => return Err("a locked option needs a reason".into()),
            why => Some(why),
        },
    };
    Ok(Choice {
        text: shown(Some(get("text")?))?,
        locked,
    })
}

fn kind(value: Option<&Value>) -> &'static str {
    value.map_or("nothing", Value::type_name)
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the caller checked n is whole and below 1e15 in magnitude, which an i64 holds exactly"
)]
fn float_to_i64(n: f64) -> i64 {
    n as i64
}

fn whole(value: &Value) -> Option<i64> {
    match *value {
        Value::Integer(n) => Some(n),
        Value::Number(n) if n.fract() == 0.0 && n.abs() < 1e15 => Some(float_to_i64(n)),
        _ => None,
    }
}

fn count(value: Option<Value>) -> Result<u32, String> {
    value
        .as_ref()
        .and_then(whole)
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| (1..=MAX_STACK).contains(n))
        .ok_or_else(|| "a count must be a whole number of at least 1".into())
}

/// An entity id: a whole number from 1.
fn entity(value: Option<Value>) -> Result<u32, String> {
    value
        .as_ref()
        .and_then(whole)
        .and_then(|n| u32::try_from(n).ok())
        .filter(|&n| n >= 1)
        .ok_or_else(|| "expected an entity: a handle, or its id".into())
}

/// An amount of damage, healing or XP: a whole number up to `MAX_AMOUNT`, from `least`.
fn amount(value: Option<Value>, least: u32) -> Result<u32, String> {
    value
        .as_ref()
        .and_then(whole)
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| (least..=MAX_AMOUNT).contains(n))
        .ok_or_else(|| format!("an amount is a whole number from {least} to {MAX_AMOUNT}"))
}

fn strike_kind(value: Option<Value>) -> Result<StrikeKind, String> {
    match text(value)?.as_str() {
        "hit" => Ok(StrikeKind::Hit),
        "miss" => Ok(StrikeKind::Miss),
        "sure" => Ok(StrikeKind::Sure),
        other => Err(format!(
            "a blow's kind is \"hit\", \"miss\" or \"sure\", not {other:?}"
        )),
    }
}

/// One end of a `random` range.
fn bound(value: Option<Value>) -> Option<i32> {
    let limit = i64::from(MAX_AMOUNT);
    let n = value.as_ref().and_then(whole)?;
    (-limit..=limit)
        .contains(&n)
        .then(|| i32::try_from(n).ok())?
}

impl Keys {
    fn item(&self, value: Option<Value>) -> Result<u32, String> {
        let key = text(value)?;
        let id = self.items.get(&key).copied();
        id.ok_or_else(|| format!("there is no item {key}"))
    }

    fn shop(&self, value: Option<Value>) -> Result<Option<u32>, String> {
        let key = match value {
            None | Some(Value::Nil) => return Ok(None),
            some => text(some)?,
        };
        let id = self.shop_keys.iter().find(|(_, k)| **k == key);
        id.map(|(&id, _)| Some(id))
            .ok_or_else(|| format!("there is no shop {key}"))
    }

    fn stat(&self, value: Option<Value>) -> Result<StatId, String> {
        let key = text(value)?;
        let id = self.stats.get(&key).copied();
        id.ok_or_else(|| format!("there is no stat {key}"))
    }

    /// A container key, or the pack when there is none.
    fn held(value: Option<Value>) -> Result<Held, String> {
        match value {
            None | Some(Value::Nil) => Ok(Held::Inventory),
            Some(Value::String(key)) => {
                let key = key.to_string_lossy();
                Held::from_key(&key).ok_or_else(|| format!("there is no container {key}"))
            }
            Some(other) => Err(format!(
                "a container is named by its key, not {}",
                kind(Some(&other))
            )),
        }
    }

    fn var(&self, value: Option<Value>) -> Result<Var, String> {
        let key = text(value)?;
        let var = self.vars.get(&key).copied();
        var.ok_or_else(|| format!("there is no var {key}"))
    }

    /// One side of an exchange, `{ [item key] = count }`, in item id order.
    fn side(&self, value: Value) -> Result<Vec<(u32, u32)>, String> {
        let table: Table = match value {
            Value::Nil => return Ok(Vec::new()),
            Value::Table(table) => table,
            _ => return Err("take and give are tables of item = count".into()),
        };
        let mut side = Vec::new();
        for pair in table.pairs::<Value, Value>() {
            let (key, number) = pair.map_err(|e| e.to_string())?;
            side.push((self.item(Some(key))?, count(Some(number))?));
        }
        side.sort_unstable();
        Ok(side)
    }

    /// `boolean` is set when the answer to a var must be given as true or false.
    pub(super) fn request(
        &self,
        values: MultiValue,
        boolean: &mut bool,
    ) -> Result<Request, String> {
        let mut values = values.into_iter();
        let name = text(values.next())?;
        Ok(match name.as_str() {
            "say" => Request::Say(shown(values.next())?),
            "message" => Request::Message(shown(values.next())?),
            "wait_ticks" => {
                let ticks = values.next().as_ref().and_then(whole);
                let ticks = ticks.and_then(|n| u32::try_from(n).ok());
                match ticks.filter(|n| (1..=MAX_WAIT_TICKS).contains(n)) {
                    Some(n) => Request::Wait(n),
                    None => {
                        return Err(format!(
                            "wait_ticks takes a whole number of ticks from 1 to {MAX_WAIT_TICKS}"
                        ));
                    }
                }
            }
            "random" => {
                let range = bound(values.next()).zip(bound(values.next()));
                match range.filter(|(low, high)| low <= high) {
                    Some((low, high)) => Request::Random { low, high },
                    None => {
                        return Err(format!(
                            "random takes a whole number n, or low and high with low not above high, within {MAX_AMOUNT}"
                        ));
                    }
                }
            }
            "add_xp" => Request::AddXp {
                stat: self.stat(values.next())?,
                amount: amount(values.next(), 1)?,
            },
            "combat_stat" => Request::CombatStat {
                target: entity(values.next())?,
                stat: {
                    let word = text(values.next())?;
                    CombatStat::from_word(&word).ok_or_else(|| {
                        format!("{word:?} is not a combat number (attack, strength, defence, accuracy, damage, armour, speed, boost, range)")
                    })?
                },
            },
            "take_sure" => Request::TakeSure,
            "take_shot" => Request::TakeShot {
                target: entity(values.next())?,
            },
            "ability" => {
                let id = text(values.next())?.parse::<u32>().map_err(|_| {
                    "an ability is named by its number, as an attack's option".to_string()
                })?;
                let word = text(values.next())?;
                let field = match word.as_str() {
                    "accuracy" => AbilityField::Accuracy,
                    "hits" => AbilityField::Hits,
                    "hit" => AbilityField::Hit(amount(values.next(), 1)?),
                    "bleed_percent" => AbilityField::BleedPercent,
                    "bleed_beats" => AbilityField::BleedBeats,
                    "stun" => AbilityField::Stun,
                    "guard_percent" => AbilityField::GuardPercent,
                    "guard_beats" => AbilityField::GuardBeats,
                    "heal" => AbilityField::Heal,
                    "sure" => AbilityField::Sure,
                    other => {
                        return Err(format!(
                            "{other:?} is not an ability number (accuracy, hits, hit, bleed_percent, bleed_beats, stun, guard_percent, guard_beats, heal, sure)"
                        ));
                    }
                };
                Request::AbilityStat { id, field }
            }
            "guard" => Request::Guard {
                percent: amount(values.next(), 1)?.min(100),
                beats: amount(values.next(), 1)?,
            },
            "mark" => Request::Mark {
                target: entity(values.next())?,
                beats: amount(values.next(), 1)?,
                reach: amount(values.next(), 0)?.min(MOST_REACH),
            },
            "on_mark" => Request::OnMark(entity(values.next())?),
            "near" => Request::Near {
                tiles: amount(values.next(), 1)?,
                nth: amount(values.next(), 1)?,
            },
            "marked" => Request::Marked(amount(values.next(), 1)?),
            "go_for" => Request::GoFor(entity(values.next())?),
            "call_in" => {
                let key = text(values.next())?;
                let npc = key.strip_prefix("npc.").ok_or("call_in takes an npc key")?;
                Request::CallIn {
                    npc: npc.to_string(),
                    amount: amount(values.next(), 1)?,
                }
            }
            "enter_instance" => Request::EnterInstance(text(values.next())?),
            "leave_instance" => Request::LeaveInstance,
            "noise" => Request::Noise(amount(values.next(), 1)?),
            "sure" => Request::Sure(amount(values.next(), 1)?),
            "afflict" => {
                let target = entity(values.next())?;
                let kind = match text(values.next())?.as_str() {
                    "bleed" => Affliction::Bleed {
                        amount: amount(values.next(), 0)?,
                        beats: amount(values.next(), 1)?,
                    },
                    "stun" => Affliction::Stun {
                        beats: amount(values.next(), 1)?,
                    },
                    other => {
                        return Err(format!("{other:?} is not an affliction (bleed, stun)"));
                    }
                };
                Request::Afflict { target, kind }
            }
            "hp_get" => Request::Hp(entity(values.next())?),
            "hp_max" => Request::MaxHp(entity(values.next())?),
            "hp_heal" => Request::Heal {
                target: entity(values.next())?,
                amount: amount(values.next(), 1)?,
            },
            "hp_strike" => Request::Strike {
                target: entity(values.next())?,
                amount: amount(values.next(), 0)?,
                kind: strike_kind(values.next())?,
            },
            "options" => {
                let options: Result<Vec<Choice>, String> = values.map(choice).collect();
                let options = options?;
                if !(1..=MAX_OPTIONS).contains(&options.len()) {
                    return Err(format!("options takes 1 to {MAX_OPTIONS} choices"));
                }
                Request::Options(options)
            }
            "has" => Request::Has {
                item: self.item(values.next())?,
                count: count(values.next())?,
                held: Keys::held(values.next())?,
            },
            "room" => Request::Room(self.item(values.next())?),
            "tool" => Request::Tool(self.item(values.next())?),
            "animate" => match text(values.next())?.as_str() {
                "work" => Request::Animate,
                other => return Err(format!("{other:?} is not an animation (work)")),
            },
            "exhaust" => Request::Exhaust(count(values.next())?),
            "exhausted" => Request::Exhausted,
            "owns" => Request::Owns(self.item(values.next())?),
            "exchange" | "fits" => {
                let Some(Value::Table(trade)) = values.next() else {
                    return Err(format!("{name} takes {{ take = ..., give = ... }}"));
                };
                for pair in trade.pairs::<Value, Value>() {
                    let key = text(Some(pair.map_err(|e| e.to_string())?.0))?;
                    if !["take", "give", "container"].contains(&key.as_str()) {
                        return Err(format!("{name} has no {key:?}"));
                    }
                }
                let side = |name| {
                    let value = trade.get::<Value>(name).map_err(|e| e.to_string())?;
                    self.side(value)
                };
                let held = Keys::held(trade.get::<Value>("container").ok())?;
                if !held.is_plain() {
                    return Err(
                        "exchange works on plain rows of slots: the pack or the bank".into(),
                    );
                }
                let (take, give) = (side("take")?, side("give")?);
                if name == "fits" {
                    Request::Fits { take, give, held }
                } else {
                    Request::Exchange { take, give, held }
                }
            }
            "trade" => {
                let price = values.next().as_ref().and_then(whole);
                let price = price.and_then(|n| u32::try_from(n).ok());
                let price = price
                    .filter(|&n| n >= 1)
                    .ok_or("a price is a whole number of at least 1")?;
                let currency = self.item(values.next())?;
                if !self.stacking.contains(&currency) {
                    let key = self.item_keys.get(&currency).map_or("", String::as_str);
                    return Err(format!("{key} does not stack, so it cannot be money"));
                }
                Request::Trade { price, currency }
            }
            "drop_pack" => Request::DropPack(amount(values.next(), 1)?),
            "bill" => Request::Bill {
                amount: amount(values.next(), 0)?,
                currency: self.item(values.next())?,
            },
            "open_bank" => Request::OpenBank,
            "open_exchange" => Request::OpenExchange,
            "open_departures" => Request::OpenDepartures,
            "open_shop" => Request::OpenShop(self.shop(values.next())?),
            "var" => {
                let var = self.var(values.next())?;
                *boolean = var.boolean;
                Request::Var {
                    var: var.id,
                    default: var.default,
                }
            }
            "set_var" => {
                let var = self.var(values.next())?;
                let given = values.next();
                let value = match &given {
                    Some(Value::Boolean(b)) if var.boolean => Some(i32::from(*b)),
                    Some(v) if !var.boolean => whole(v).and_then(|n| i32::try_from(n).ok()),
                    _ => None,
                };
                Request::SetVar {
                    var: var.id,
                    value: value.ok_or("that value does not fit the var's type")?,
                    default: var.default,
                }
            }
            "fit_implant" => Request::FitImplant(self.item(values.next())?),
            "remove_implant" => Request::RemoveImplant(self.item(values.next())?),
            "recharge" => Request::Recharge,
            "charge" => Request::Charge,
            "relocate" => Request::Relocate,
            "level_of" => Request::Level(self.stat(values.next())?),
            "move_to" => {
                let bad = || "move_to takes whole numbers x, y and level".to_string();
                let mut number = || values.next().as_ref().and_then(whole).ok_or_else(bad);
                let (x, y, level) = (number()?, number()?, number()?);
                Request::MoveTo {
                    x: i32::try_from(x).map_err(|_| bad())?,
                    y: i32::try_from(y).map_err(|_| bad())?,
                    level: i16::try_from(level).map_err(|_| bad())?,
                }
            }
            other => return Err(format!("unknown request {other:?}")),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_reject_what_does_not_fit_instead_of_wrapping() {
        assert_eq!(count(Some(Value::Integer(5))), Ok(5));
        assert_eq!(count(Some(Value::Number(7.0))), Ok(7));
        let cap = i64::from(MAX_STACK);
        assert_eq!(count(Some(Value::Integer(cap))), Ok(MAX_STACK));
        for bad in [
            Value::Integer(0),
            Value::Integer(-1),
            Value::Integer(cap + 1),
            Value::Integer(i64::from(u32::MAX) + 2), // would wrap to 1 with `as u32`
            Value::Integer(i64::MIN),
            Value::Number(f64::NAN),
            Value::Number(f64::INFINITY),
            Value::Number(1e300),
            Value::Number(-3.0),
            Value::Number(2.5),
        ] {
            assert!(count(Some(bad.clone())).is_err(), "{bad:?}");
        }
        assert!(count(None).is_err());
    }
}
