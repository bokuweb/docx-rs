use std::io::Read;
use std::str::FromStr;

use super::*;

pub(crate) fn ignore_element<R: Read>(el: XMLElement, ignore: XMLElement, r: &mut EventReader<R>) {
    if ignore == el {
        // The iterator stops on EOF or a parse error even if the end tag is missing.
        for event in r {
            if let Ok(XmlEvent::EndElement { name, .. }) = event {
                let e = XMLElement::from_str(&name.local_name).unwrap();
                if e == ignore {
                    break;
                }
            }
        }
    }
}
