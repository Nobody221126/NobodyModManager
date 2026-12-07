use super::{catalog, display_name, validate_settings, Settings};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompatibilityReport {
    pub issues: Vec<CompatibilityIssue>,
    pub load_order: Vec<LoadRelation>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompatibilityIssue {
    pub mod_ids: Vec<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadRelation {
    pub before_id: String,
    pub after_id: String,
    pub message: String,
}

pub fn compatibility(home: &Path, settings: &Settings) -> Result<CompatibilityReport, String> {
    validate_settings(settings)?;
    Ok(evaluate(&catalog::inventory(home)?, &settings.enabled))
}

type Graph<'a> = BTreeMap<&'a str, BTreeSet<&'a str>>;

fn reachable<'a>(start: &'a str, graph: &Graph<'a>) -> BTreeSet<&'a str> {
    let mut seen = BTreeSet::new();
    let mut pending: Vec<_> = graph.get(start).into_iter().flatten().copied().collect();
    while let Some(id) = pending.pop() {
        if seen.insert(id) {
            pending.extend(graph.get(id).into_iter().flatten().copied());
        }
    }
    seen
}

pub(super) fn evaluate(
    all: &BTreeMap<String, catalog::Entry>,
    enabled: &BTreeSet<String>,
) -> CompatibilityReport {
    let mut issues = Vec::new();
    let mut relations = BTreeMap::new();
    let mut graph = Graph::new();
    let mut reverse = Graph::new();
    let mut conflicts = BTreeMap::<(&str, &str), BTreeSet<&str>>::new();

    for id in enabled.iter().map(String::as_str) {
        let Some(entry) = all.get(id) else {
            let name = display_name(id, id);
            issues.push(CompatibilityIssue {
                mod_ids: vec![id.into()],
                message: format!("{name} is selected but its package is missing or unsupported. Install it or disable it."),
            });
            continue;
        };
        let name = entry.label();
        for dep in &entry.metadata.dependencies {
            let dependency = dep.guid.as_str();
            let requirement = dep.version_req.as_deref();
            let target = all.get(dependency);
            let target_name = target.map_or_else(
                || display_name(dependency, dependency),
                |target| display_name(dependency, &target.metadata.name),
            );
            let required = requirement.map_or_else(
                || target_name.clone(),
                |version| format!("{target_name} {version}"),
            );
            let message = match target {
                None if dep.hard => Some(format!(
                    "{name} requires {required}, which is missing. Install it or disable {name}."
                )),
                Some(_) if !enabled.contains(dependency) && dep.hard => Some(format!(
                    "{name} requires {required}, which is disabled. Enable it or disable {name}."
                )),
                Some(target) if enabled.contains(dependency) => {
                    graph.entry(dependency).or_default().insert(id);
                    reverse.entry(id).or_default().insert(dependency);
                    match requirement.map(|req| catalog::satisfies(&target.metadata.version, req)).transpose() {
                        Ok(None | Some(true)) => {
                            let kind = if dep.hard { "required" } else { "optional" };
                            let target = target.label();
                            relations.entry((dependency, id)).or_insert_with(|| LoadRelation {
                                before_id: dependency.into(),
                                after_id: id.into(),
                                message: format!("{target} before {name} ({kind} dependency)."),
                            });
                            None
                        }
                        Ok(Some(false)) => Some(format!("{name} requires {required}. Installed: {}. Install a compatible version of {target_name} or disable {name}.", target.metadata.version)),
                        Err(error) => Some(format!("{name} requires {required}. {error}. Check the requirement or disable {name}.")),
                    }
                }
                _ => None,
            };
            if let Some(message) = message {
                issues.push(CompatibilityIssue {
                    mod_ids: vec![id.into(), dependency.into()],
                    message,
                });
            }
        }
        for other in entry.metadata.incompatibilities.iter().map(String::as_str) {
            if enabled.contains(other) && all.contains_key(other) {
                let mut pair = [id, other];
                pair.sort_unstable();
                conflicts.entry((pair[0], pair[1])).or_default().insert(id);
            }
        }
    }

    for ((left, right), declarations) in conflicts {
        let names = declarations
            .iter()
            .map(|id| all[*id].label())
            .collect::<Vec<_>>()
            .join(", ");
        issues.push(CompatibilityIssue {
            mod_ids: vec![left.into(), right.into()],
            message: format!(
                "{} and {} are declared incompatible by {names}. The mod metadata provides no reason. Disable one or install compatible versions.",
                all[left].label(), all[right].label()
            ),
        });
    }

    let mut cycle_members = BTreeSet::new();
    for id in graph.keys().copied() {
        if cycle_members.contains(id) {
            continue;
        }
        let after = reachable(id, &graph);
        if !after.contains(id) {
            continue;
        }
        let before = reachable(id, &reverse);
        let cycle: Vec<_> = after.intersection(&before).copied().collect();
        cycle_members.extend(cycle.iter().copied());
        let involved = cycle
            .iter()
            .map(|id| all[*id].label())
            .collect::<Vec<_>>()
            .join(", ");
        issues.push(CompatibilityIssue {
            mod_ids: cycle.into_iter().map(str::to_owned).collect(),
            message: format!("Dependency cycle involving {involved}. Disable a mod or install compatible versions to break the cycle."),
        });
    }
    relations.retain(|(before, after), _| {
        !cycle_members.contains(before) && !cycle_members.contains(after)
    });
    CompatibilityReport {
        issues,
        load_order: relations.into_values().collect(),
    }
}
