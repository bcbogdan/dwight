//! Property lists in any format macOS reads, including old-style `.strings` files.
#![allow(unsafe_code)]

use std::ptr::null_mut;

use objc2_core_foundation::{
    CFArray, CFBoolean, CFBundle, CFData, CFDictionary, CFLocale, CFNumber,
    CFPropertyListCreateWithData, CFRetained, CFString, CFType,
};

pub struct Dict(CFRetained<CFDictionary<CFString, CFType>>);

impl Dict {
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let data = CFData::from_bytes(bytes);
        // SAFETY: the format and error pointers may be null. 0 asks for an immutable result.
        let list =
            unsafe { CFPropertyListCreateWithData(None, Some(&data), 0, null_mut(), null_mut()) }?;
        Self::from_value(list)
    }

    fn from_value(value: CFRetained<CFType>) -> Option<Self> {
        let dict = value.downcast::<CFDictionary>().ok()?;
        // SAFETY: property list dictionaries have string keys, and every value is a CF object.
        Some(Self(unsafe { CFRetained::cast_unchecked(dict) }))
    }

    fn get(&self, key: &str) -> Option<CFRetained<CFType>> {
        self.0.get(&CFString::from_str(key))
    }

    pub fn string(&self, key: &str) -> Option<String> {
        Some(self.get(key)?.downcast_ref::<CFString>()?.to_string())
    }

    pub fn dict(&self, key: &str) -> Option<Self> {
        Self::from_value(self.get(key)?)
    }

    pub fn keys(&self) -> Vec<String> {
        self.0
            .to_vecs()
            .0
            .iter()
            .map(|key| key.to_string())
            .collect()
    }

    /// Old bundles write booleans as numbers or strings, which macOS accepts.
    pub fn flag(&self, key: &str) -> bool {
        let Some(value) = self.get(key) else {
            return false;
        };
        if let Some(value) = value.downcast_ref::<CFBoolean>() {
            return value.as_bool();
        }
        if let Some(value) = value.downcast_ref::<CFNumber>() {
            return value.as_i64().is_some_and(|number| number != 0);
        }
        value.downcast_ref::<CFString>().is_some_and(|text| {
            matches!(
                text.to_string().to_lowercase().as_str(),
                "1" | "yes" | "true"
            )
        })
    }
}

pub fn preferred_languages() -> Vec<String> {
    CFLocale::preferred_languages().map_or_else(Vec::new, |list| strings(&list))
}

/// The entries of `available` in a language the user reads, best first.
pub fn best_localizations(available: &[String], preferred: &[String]) -> Vec<String> {
    let array = |texts: &[String]| {
        let texts: Vec<_> = texts.iter().map(|text| CFString::from_str(text)).collect();
        CFArray::from_retained_objects(&texts)
    };
    let preferred_codes: Vec<_> = preferred.iter().map(|tag| language_code(tag)).collect();
    let (available, preferred) = (array(available), array(preferred));
    // SAFETY: both arrays hold only strings.
    let best = unsafe {
        CFBundle::localizations_for_preferences(
            Some(available.as_opaque()),
            Some(preferred.as_opaque()),
        )
    };
    let mut best = best.map_or_else(Vec::new, |list| strings(&list));
    // Without a match macOS picks some other language, which is worse than the bundle's own name.
    best.retain(|found| preferred_codes.contains(&language_code(found)));
    best
}

fn language_code(tag: &str) -> &str {
    tag.split(['-', '_']).next().unwrap_or(tag)
}

fn strings(list: &CFArray) -> Vec<String> {
    // SAFETY: both callers pass arrays that macOS documents as holding strings.
    let list = unsafe { list.cast_unchecked::<CFString>() };
    list.iter().map(|text| text.to_string()).collect()
}
