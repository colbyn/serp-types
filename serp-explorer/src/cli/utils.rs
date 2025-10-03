use std::path::PathBuf;

pub fn resolve_file_path_patterns<I>(patterns: I) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>>
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    fn has_glob_chars(s: &str) -> bool {
        s.bytes()
            .any(|b| matches!(b, b'*' | b'?' | b'[' | b'{' ))
    }

    let mut out = Vec::<PathBuf>::new();
    for raw in patterns {
        let p = raw.as_ref();
        if p == "-" {
            out.push(PathBuf::from("-"));
            continue;
        }

        if has_glob_chars(p) {
            let mut matched_any = false;
            for entry in glob::glob(p)? {
                match entry {
                    Ok(path) => {
                        matched_any = true;
                        out.push(path);
                    }
                    Err(e) => return Err(Box::new(e)),
                }
            }
            if !matched_any {
                return Err(format!("glob pattern matched no files: {p}").into());
            }
        } else {
            out.push(PathBuf::from(p));
        }
    }
    let out = out
        .into_iter()
        .map(|x| {
            x.to_str().unwrap().to_owned()
        })
        .collect::<indexmap::IndexSet<_>>()
        .into_iter()
        .map(|x| PathBuf::from(x))
        .collect::<Vec<_>>();
    Ok(out)
}
