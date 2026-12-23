// Детерминированный построитель минимальных core WASM-фикстур без внешних зависимостей.
// Байты соответствуют спецификации WebAssembly binary format (version 1).

pub const I32: u8 = 0x7f;
pub const I64: u8 = 0x7e;
pub const F32: u8 = 0x7d;
pub const F64: u8 = 0x7c;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fixture {
    pub name: &'static str,
    pub wasm_hex: String,
    pub auxiliary_exports: Vec<&'static str>,
    pub expect: &'static str,
    pub error_variant: Option<&'static str>,
    pub runtime_check: Option<&'static str>,
}

pub fn push_uleb(out: &mut Vec<u8>, mut value: u32) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

pub fn section(id: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![id];
    push_uleb(&mut out, payload.len() as u32);
    out.extend_from_slice(payload);
    out
}

pub fn header() -> Vec<u8> {
    vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00]
}

fn name(out: &mut Vec<u8>, text: &str) {
    push_uleb(out, text.len() as u32);
    out.extend_from_slice(text.as_bytes());
}

fn vec_bytes(out: &mut Vec<u8>, items: &[Vec<u8>]) {
    push_uleb(out, items.len() as u32);
    for item in items {
        out.extend_from_slice(item);
    }
}

pub fn type_section(types: &[(&[u8], &[u8])]) -> Vec<u8> {
    let mut body = Vec::new();
    let entries: Vec<Vec<u8>> = types
        .iter()
        .map(|(params, results)| {
            let mut entry = vec![0x60];
            vec_bytes(
                &mut entry,
                &params.iter().map(|ty| vec![*ty]).collect::<Vec<_>>(),
            );
            vec_bytes(
                &mut entry,
                &results.iter().map(|ty| vec![*ty]).collect::<Vec<_>>(),
            );
            entry
        })
        .collect();
    vec_bytes(&mut body, &entries);
    section(1, &body)
}

pub fn import_section(imports: &[(&str, &str, u32)]) -> Vec<u8> {
    let mut body = Vec::new();
    let entries: Vec<Vec<u8>> = imports
        .iter()
        .map(|(module, field, type_index)| {
            let mut entry = Vec::new();
            name(&mut entry, module);
            name(&mut entry, field);
            entry.push(0x00);
            push_uleb(&mut entry, *type_index);
            entry
        })
        .collect();
    vec_bytes(&mut body, &entries);
    section(2, &body)
}

pub fn function_section(type_indices: &[u32]) -> Vec<u8> {
    let mut body = Vec::new();
    vec_bytes(
        &mut body,
        &type_indices
            .iter()
            .map(|index| {
                let mut entry = Vec::new();
                push_uleb(&mut entry, *index);
                entry
            })
            .collect::<Vec<_>>(),
    );
    section(3, &body)
}

pub fn export_section(exports: &[(&str, u32)]) -> Vec<u8> {
    let mut body = Vec::new();
    let entries: Vec<Vec<u8>> = exports
        .iter()
        .map(|(field, index)| {
            let mut entry = Vec::new();
            name(&mut entry, field);
            entry.push(0x00);
            push_uleb(&mut entry, *index);
            entry
        })
        .collect();
    vec_bytes(&mut body, &entries);
    section(7, &body)
}

pub fn code_section(bodies: &[&[u8]]) -> Vec<u8> {
    let mut body = Vec::new();
    let entries: Vec<Vec<u8>> = bodies
        .iter()
        .map(|code| {
            let mut entry = vec![0x00]; // 0 local declarations
            entry.extend_from_slice(code);
            let mut wrapped = Vec::new();
            push_uleb(&mut wrapped, entry.len() as u32);
            wrapped.extend_from_slice(&entry);
            wrapped
        })
        .collect();
    vec_bytes(&mut body, &entries);
    section(10, &body)
}

pub fn concat(parts: &[Vec<u8>]) -> Vec<u8> {
    let mut out = header();
    for part in parts {
        out.extend_from_slice(part);
    }
    out
}

pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(DIGITS[(byte >> 4) as usize] as char);
        out.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    out
}

pub fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    let (pairs, rem) = text.as_bytes().as_chunks::<2>();
    if !rem.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(pairs.len());
    for pair in pairs {
        let hi = (pair[0] as char).to_digit(16)?;
        let lo = (pair[1] as char).to_digit(16)?;
        out.push(((hi << 4) | lo) as u8);
    }
    Some(out)
}

fn fixture(
    name: &'static str,
    bytes: Vec<u8>,
    auxiliary_exports: Vec<&'static str>,
    expect: &'static str,
    error_variant: Option<&'static str>,
    runtime_check: Option<&'static str>,
) -> Fixture {
    Fixture {
        name,
        wasm_hex: hex(&bytes),
        auxiliary_exports,
        expect,
        error_variant,
        runtime_check,
    }
}

/// Все golden-фикстуры в детерминированном порядке.
pub fn build_fixtures() -> Vec<Fixture> {
    let mut fixtures = Vec::new();

    // 1. Валидный модуль: allowlisted импорт + i32.add, строгий экспорт validate_tx.
    let valid = concat(&[
        type_section(&[(&[I32, I32], &[I32])]),
        import_section(&[("ph_host", "blake3_256", 0)]),
        function_section(&[0]),
        export_section(&[("validate_tx", 1)]),
        code_section(&[&[0x41, 0x01, 0x41, 0x02, 0x6a, 0x41, 0x03, 0x10, 0x00, 0x0b]]),
    ]);
    fixtures.push(fixture(
        "valid_deterministic",
        valid,
        vec![],
        "pass",
        None,
        Some("instantiate"),
    ));

    // 2. Float вне диапазона 0x92..0xA6 (0x2a f32.load, 0x43 f32.const)
    // и внутри (0x92 f32.add).
    let float_ops = concat(&[
        type_section(&[(&[], &[])]),
        function_section(&[0]),
        export_section(&[("validate_tx", 0)]),
        code_section(&[&[
            0x41, 0x00, 0x2a, 0x02, 0x00, 0x1a, 0x43, 0x00, 0x00, 0x80, 0x3f, 0x92, 0x1a, 0x0b,
        ]]),
    ]);
    fixtures.push(fixture(
        "float_const_and_group",
        float_ops,
        vec![],
        "reject",
        Some("FloatInstruction"),
        None,
    ));

    // 3. Случайность из env.
    let random_import = concat(&[
        type_section(&[(&[], &[])]),
        import_section(&[("env", "random_get", 0)]),
        export_section(&[("validate_tx", 0)]),
    ]);
    fixtures.push(fixture(
        "random_import",
        random_import,
        vec![],
        "reject",
        Some("DisallowedImport"),
        None,
    ));

    // 4. Wall-clock из env.
    let clock_import = concat(&[
        type_section(&[(&[], &[])]),
        import_section(&[("env", "now", 0)]),
        export_section(&[("validate_tx", 0)]),
    ]);
    fixtures.push(fixture(
        "clock_import",
        clock_import,
        vec![],
        "reject",
        Some("DisallowedImport"),
        None,
    ));

    // 5. Повреждённый WASM (усечённый заголовок).
    fixtures.push(fixture(
        "malformed_wasm",
        vec![0x00, 0x61, 0x73, 0x6d],
        vec![],
        "reject",
        Some("MalformedWasm"),
        None,
    ));

    // 6. Auxiliary-экспорт с float → warning, модуль не отклоняется.
    let aux_float = concat(&[
        type_section(&[(&[], &[])]),
        function_section(&[0]),
        export_section(&[("aux_helper", 0)]),
        code_section(&[&[
            0x44, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf0, 0x3f, 0x1a, 0x0b,
        ]]),
    ]);
    fixtures.push(fixture(
        "auxiliary_float_warn",
        aux_float,
        vec!["aux_helper"],
        "warn",
        None,
        None,
    ));

    // 7. Auxiliary-функция достижима из строгого экспорта → reject (fail-closed).
    let hidden_float = concat(&[
        type_section(&[(&[], &[])]),
        function_section(&[0, 0]),
        export_section(&[("validate_tx", 1), ("aux_helper", 2)]),
        code_section(&[
            &[0x10, 0x02, 0x0b],
            &[0x43, 0x00, 0x00, 0x80, 0x3f, 0x1a, 0x0b],
        ]),
    ]);
    fixtures.push(fixture(
        "auxiliary_float_hidden_in_strict",
        hidden_float,
        vec!["aux_helper"],
        "reject",
        Some("FloatInstruction"),
        None,
    ));

    // 8. Компонентный WASM (не core module) → reject.
    fixtures.push(fixture(
        "component_encoding_rejected",
        vec![0x00, 0x61, 0x73, 0x6d, 0x0d, 0x00, 0x01, 0x00],
        vec![],
        "reject",
        Some("MalformedWasm"),
        None,
    ));

    // 9. Float-тип в сигнатуре строгого экспорта → reject.
    let float_signature = concat(&[
        type_section(&[(&[], &[F32])]),
        function_section(&[0]),
        export_section(&[("validate_tx", 0)]),
        code_section(&[&[0x43, 0x00, 0x00, 0x80, 0x3f, 0x0b]]),
    ]);
    fixtures.push(fixture(
        "float_type_signature",
        float_signature,
        vec![],
        "reject",
        Some("FloatInstruction"),
        None,
    ));

    // 10. Импорт с правильным модулем, но без allowlist → reject и на уровне wasmi.
    let unknown_host = concat(&[
        type_section(&[(&[I32, I32], &[I32])]),
        import_section(&[("ph_host", "get_wall_clock", 0)]),
        export_section(&[("validate_tx", 0)]),
    ]);
    fixtures.push(fixture(
        "unknown_host_import",
        unknown_host,
        vec![],
        "reject",
        Some("DisallowedImport"),
        Some("reject_imports"),
    ));

    fixtures
}
