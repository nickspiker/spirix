// build.rs
fn main() {
    // Skip code generation for docs.rs
    if std::env::var("DOCS_RS").is_ok() {
        return;
    }
    // Fractions run from the primitive rungs up thru the limb rungs; exponents stop at i128. A limb rung pairs with i16 and up only: an exponent has to be able to count its own fraction's bits, and 256 does not fit an i8.
    let pairs = |f: &str, e: &str| !(f.starts_with("crate::core::int::") && e == "i8");
    let exponent_types = ["i8", "i16", "i32", "i64", "i128"];
    let fraction_types = [
        "i8",
        "i16",
        "i32",
        "i64",
        "i128",
        "crate::core::int::F8",
        "crate::core::int::F9",
        "crate::core::int::FA",
        "crate::core::int::FB",
        "crate::core::int::FC",
    ];

    // Start with the necessary imports
    let mut content = String::from("use crate::Scalar;\n\n");

    for &sf in &fraction_types {
        for &se in &exponent_types {
            for &df in &fraction_types {
                for &de in &exponent_types {
                    if !pairs(sf, se) || !pairs(df, de) {
                        continue;
                    }
                    // Skip identical conversions (handled by blanket impl)
                    if sf == df && se == de {
                        continue;
                    }

                    // Add the From implementation directly
                    content += &format!(
                        r#"
impl From<Scalar<{sf}, {se}>> for Scalar<{df}, {de}> {{
    fn from(source: Scalar<{sf}, {se}>) -> Self {{
        Self::from(&source)
    }}
}}
"#,
                        sf = sf,
                        se = se,
                        df = df,
                        de = de
                    );
                }
            }
        }
    }

    std::fs::write("src/generated_conversions.rs", content)
        .expect("Failed to write generated code");
}
