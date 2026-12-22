//! "Did you mean": the name most like one that is not there.

/// How many letters have to be put in, taken out or changed to make `a` of `b`; two swapped neighbours are one change.
fn distance(a: &[char], b: &[char]) -> usize {
    let mut before: Vec<usize> = Vec::new();
    let mut last: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut row = vec![i + 1];
        for (j, y) in b.iter().enumerate() {
            let mut least = (last[j] + usize::from(x != y)).min(last[j + 1] + 1);
            least = least.min(row[j] + 1);
            if i > 0 && j > 0 && *x == b[j - 1] && a[i - 1] == *y {
                least = least.min(before[j - 1] + 1);
            }
            row.push(least);
        }
        before = std::mem::replace(&mut last, row);
    }
    last[b.len()]
}

/// The one of `names` most like `wanted`, if any is close enough to be a slip of it. The first of equals.
pub fn nearest<'a>(wanted: &str, names: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let wanted: Vec<char> = wanted.chars().collect();
    // The `item.` in front is not part of what was misspelt.
    let name = wanted.rsplit(|c| *c == '.').next().map_or(0, <[char]>::len);
    let most = (name / 3).clamp(1, 4);
    names
        .into_iter()
        .map(|name| (distance(&wanted, &name.chars().collect::<Vec<_>>()), name))
        .filter(|(far, _)| *far <= most)
        .min_by_key(|(far, _)| *far)
        .map(|(_, name)| name)
}

/// `; did you mean X?`, or nothing.
pub fn did_you_mean<'a>(wanted: &str, names: impl IntoIterator<Item = &'a str>) -> String {
    nearest(wanted, names).map_or_else(String::new, |name| format!("; did you mean {name}?"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slips_are_found_and_other_things_are_not() {
        let names = [
            "item.plank",
            "item.plate_helm",
            "item.scrap_steel",
            "npc.plank",
        ];
        assert_eq!(nearest("item.plnak", names), Some("item.plank"));
        assert_eq!(nearest("item.scrapsteel", names), Some("item.scrap_steel"));
        assert_eq!(nearest("item.kettle", names), None);
        assert_eq!(nearest("item.pie", names), None);
        assert_eq!(
            did_you_mean("item.plan", names),
            "; did you mean item.plank?"
        );
        assert_eq!(did_you_mean("item.plank", []), "");
    }
}
