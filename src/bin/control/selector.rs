use std::ffi::OsString;

use agent_security_layer::selector::{
    Requirement, Selector, SelectorConstraints, SelectorError, SelectorRelationship,
};

use crate::Failure;

type Pairs<'a> = Vec<(&'a str, Vec<&'a str>)>;

#[derive(Default)]
struct Fields<'a> {
    arches: Vec<&'a str>,
    builds: Vec<&'a str>,
    prefixes: Vec<&'a str>,
    kconfig: Pairs<'a>,
    labels: Pairs<'a>,
}

impl Fields<'_> {
    fn selector(&self) -> Result<Selector, Failure> {
        let kconfig = requirements(&self.kconfig);
        let labels = requirements(&self.labels);
        Selector::new(SelectorConstraints {
            architectures: present(&self.arches),
            kernel_build_ids: present(&self.builds),
            kernel_release_prefixes: present(&self.prefixes),
            kernel_config: present(&kconfig),
            labels: present(&labels),
        })
        .map_err(selector_failure)
    }
}

fn requirements<'a>(entries: &'a Pairs<'a>) -> Vec<Requirement<'a>> {
    entries
        .iter()
        .map(|(key, alternatives)| Requirement { key, alternatives })
        .collect()
}

fn present<T>(items: &[T]) -> Option<&[T]> {
    (!items.is_empty()).then_some(items)
}

fn selector_failure(error: SelectorError) -> Failure {
    use SelectorError::*;
    match error {
        EmptyConstraint | LimitExceeded | InvalidText | DuplicateKey | InvalidNativeInput => {
            Failure::Data
        }
        AllocationFailed | UnexpectedNativeStatus(_) => Failure::Backend,
    }
}

fn value<'a>(args: &mut impl Iterator<Item = &'a OsString>) -> Result<&'a str, Failure> {
    args.next()
        .ok_or(Failure::Usage)?
        .to_str()
        .ok_or(Failure::Data)
}

fn add_pair<'a>(pairs: &mut Pairs<'a>, key: &'a str, value: &'a str) {
    if let Some((_, values)) = pairs.iter_mut().find(|(existing, _)| *existing == key) {
        values.push(value);
    } else {
        pairs.push((key, vec![value]));
    }
}

pub(super) fn compare(operands: &[OsString]) -> Result<String, Failure> {
    let mut args = operands.iter();
    let mut left = Fields::default();
    let mut right = Fields::default();
    let mut fields = &mut left;
    let mut separated = false;
    while let Some(option) = args.next() {
        match option.to_str() {
            Some("--") if !separated => {
                fields = &mut right;
                separated = true;
            }
            Some("--arch") => fields.arches.push(value(&mut args)?),
            Some("--build-id") => fields.builds.push(value(&mut args)?),
            Some("--release-prefix") => fields.prefixes.push(value(&mut args)?),
            Some("--kconfig") => {
                add_pair(&mut fields.kconfig, value(&mut args)?, value(&mut args)?)
            }
            Some("--label") => add_pair(&mut fields.labels, value(&mut args)?, value(&mut args)?),
            _ => return Err(Failure::Usage),
        }
    }
    if !separated {
        return Err(Failure::Usage);
    }
    let relationship = left
        .selector()?
        .compare(&right.selector()?)
        .map_err(selector_failure)?;
    let value = match relationship {
        SelectorRelationship::ProvenDisjoint => "proven_disjoint",
        SelectorRelationship::NotProvenDisjoint => "not_proven_disjoint",
    };
    Ok(format!("\"relationship\":\"{value}\""))
}
