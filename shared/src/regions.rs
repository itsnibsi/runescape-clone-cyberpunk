use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

pub const REGIONS_FILE: &str = "regions.toml";

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Region {
    pub id: String,
    pub min: [i32; 2],
    pub max: [i32; 2],
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RegionFile {
    #[serde(default)]
    region: Vec<Region>,
}

/// The JSON Schema of `regions.toml`.
#[cfg(feature = "schema")]
pub fn schema() -> schemars::Schema {
    let settings = schemars::generate::SchemaSettings::draft07();
    settings
        .into_generator()
        .into_root_schema_for::<RegionFile>()
}

impl Region {
    pub fn contains_square(&self, sx: i32, sy: i32) -> bool {
        (self.min[0]..=self.max[0]).contains(&sx) && (self.min[1]..=self.max[1]).contains(&sy)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegionMap {
    regions: Vec<Region>,
}

impl RegionMap {
    pub fn new(regions: Vec<Region>) -> Result<Self, String> {
        validate(&regions)?;
        Ok(Self { regions })
    }

    pub fn regions(&self) -> &[Region] {
        &self.regions
    }

    /// The region with this id, if the map knows one.
    pub fn get(&self, id: &str) -> Option<&Region> {
        self.regions.iter().find(|r| r.id == id)
    }

    pub fn region_of(&self, sx: i32, sy: i32) -> Option<&str> {
        self.regions
            .iter()
            .find(|r| r.contains_square(sx, sy))
            .map(|r| r.id.as_str())
    }

    /// The region that owns `sx,sy` and the region that owns `nx,ny`, when they differ.
    pub fn crossing(&self, sx: i32, sy: i32, nx: i32, ny: i32) -> Option<(&str, &str)> {
        let from = self.region_of(sx, sy)?;
        let to = self.region_of(nx, ny)?;
        if from == to { None } else { Some((from, to)) }
    }

    /// Whether this square sits next to a square of another region.
    pub fn is_border(&self, sx: i32, sy: i32) -> bool {
        let Some(here) = self.region_of(sx, sy) else {
            return false;
        };
        [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().any(
            |(dx, dy)| matches!(self.region_of(sx + dx, sy + dy), Some(other) if other != here),
        )
    }

    /// Every square that is missing a region or claimed by more than one, from the given set.
    pub fn coverage_problems<'a>(
        &self,
        squares: impl IntoIterator<Item = &'a (i32, i32)>,
    ) -> Vec<String> {
        let mut problems = Vec::new();
        for &(sx, sy) in squares {
            let owners: Vec<&str> = self
                .regions
                .iter()
                .filter(|r| r.contains_square(sx, sy))
                .map(|r| r.id.as_str())
                .collect();
            match owners.as_slice() {
                [] => problems.push(format!("map square ({sx},{sy}) is not in any region")),
                [_] => {}
                _ => problems.push(format!(
                    "map square ({sx},{sy}) is in more than one region: {}",
                    owners.join(", ")
                )),
            }
        }
        problems
    }
}

fn validate(regions: &[Region]) -> Result<(), String> {
    let mut seen = BTreeMap::<&str, usize>::new();
    for (i, r) in regions.iter().enumerate() {
        if r.id.trim().is_empty() {
            return Err(format!("region #{i} has an empty id"));
        }
        if !r
            .id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
        {
            return Err(format!(
                "region {:?} id must be lowercase ascii letters, digits, '_' or '-'",
                r.id
            ));
        }
        if let Some(old) = seen.insert(&r.id, i) {
            return Err(format!(
                "region {:?} is defined twice (#{old} and #{i})",
                r.id
            ));
        }
        if r.min[0] > r.max[0] || r.min[1] > r.max[1] {
            return Err(format!("region {:?} has an empty rectangle", r.id));
        }
    }
    for (i, a) in regions.iter().enumerate() {
        for b in &regions[i + 1..] {
            if overlaps(a, b) {
                return Err(format!("regions {:?} and {:?} overlap", a.id, b.id));
            }
        }
    }
    Ok(())
}

fn overlaps(a: &Region, b: &Region) -> bool {
    a.min[0] <= b.max[0] && b.min[0] <= a.max[0] && a.min[1] <= b.max[1] && b.min[1] <= a.max[1]
}

pub fn parse(text: &str) -> Result<RegionMap, String> {
    let file: RegionFile =
        toml::from_str(text).map_err(|e| e.to_string().trim_end().to_string())?;
    RegionMap::new(file.region)
}

/// `root/regions.toml`; no file means no regions configured.
pub fn load(root: &Path) -> Result<RegionMap, String> {
    match std::fs::read_to_string(root.join(REGIONS_FILE)) {
        Ok(text) => parse(&text).map_err(|e| format!("{REGIONS_FILE}: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => RegionMap::new(Vec::new()),
        Err(e) => Err(format!("{REGIONS_FILE}: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> RegionMap {
        parse(
            r#"
[[region]]
id = "west"
min = [-99, -99]
max = [2, 99]

[[region]]
id = "east"
min = [3, -99]
max = [99, 99]
"#,
        )
        .unwrap()
    }

    #[test]
    fn a_square_belongs_to_its_region() {
        let map = sample();
        assert_eq!(map.region_of(-1, 0), Some("west"));
        assert_eq!(map.region_of(2, 5), Some("west"));
        assert_eq!(map.region_of(3, -1), Some("east"));
        assert_eq!(map.region_of(20, 0), Some("east"));
        assert_eq!(map.region_of(0, 0), Some("west"));
    }

    #[test]
    fn a_border_is_where_regions_meet() {
        let map = sample();
        assert!(map.is_border(2, 0));
        assert!(map.is_border(3, 0));
        assert!(!map.is_border(1, 0));
        assert!(!map.is_border(4, 0));
        assert_eq!(map.crossing(2, 0, 3, 0), Some(("west", "east")));
        assert_eq!(map.crossing(3, 0, 2, 0), Some(("east", "west")));
        assert_eq!(map.crossing(2, 0, 1, 0), None);
    }

    #[test]
    fn coverage_reports_missing_and_duplicate_squares() {
        let map = sample();
        let squares = vec![(1, 0), (3, 0)];
        assert!(map.coverage_problems(&squares).is_empty());
        let missing = vec![(1, 0), (200, 200)];
        let problems = map.coverage_problems(&missing);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("(200,200)"));
    }

    #[test]
    fn broken_regions_are_refused() {
        assert!(parse("[[region]]\nid = \"a\"\nmin = [5,0]\nmax = [4,0]\n").is_err());
        assert!(parse("[[region]]\nid = \"A\"\nmin = [0,0]\nmax = [1,1]\n").is_err());
        assert!(parse(
            "[[region]]\nid = \"a\"\nmin = [0,0]\nmax = [2,2]\n[[region]]\nid = \"a\"\nmin = [3,0]\nmax = [4,0]\n"
        )
        .is_err());
        assert!(parse(
            "[[region]]\nid = \"a\"\nmin = [0,0]\nmax = [2,2]\n[[region]]\nid = \"b\"\nmin = [2,0]\nmax = [4,0]\n"
        )
        .is_err());
        assert!(parse("").unwrap().regions().is_empty());
    }
}
