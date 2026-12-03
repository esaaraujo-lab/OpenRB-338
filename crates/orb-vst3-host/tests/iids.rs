//! Checklist 4 da Fase 0 — os IIDs byte a byte.
//!
//! A lição do bug do `vibez`: um byte errado no IID do `IAudioProcessor`
//! (`0x3F` em vez de `0x3D`, no último byte) e nenhum plugin carregava. O
//! `vst3-host` não escreve IIDs à mão — usa as constantes `::IID` do crate
//! `vst3` em todos os `queryInterface`/`createInstance` (verificado por
//! `grep ::IID` nas fontes do `vst3-host` 0.11.2). Este teste compara essas
//! constantes com os valores do SDK, transcritos aqui como as quatro palavras
//! de cada `DECLARE_CLASS_IID` — a ordem dos bytes dentro de cada palavra é
//! a do `FUID` do SDK, que o `vst3::support::uid` reproduz por plataforma
//! (big-endian fora do Windows).

use vst3::Interface;
use vst3::Steinberg::Vst::{IAudioProcessor, IComponent, IEditController, IHostApplication};
use vst3::Steinberg::{IPlugView, IPluginBase, IPluginFactory, TUID};

/// Os 16 bytes do IID de `a, b, c, d` na ordem do `FUID` da plataforma.
const fn iid_bytes(a: u32, b: u32, c: u32, d: u32) -> [u8; 16] {
    #[cfg(target_os = "windows")]
    {
        [
            (a & 0x000000FF) as u8,
            ((a & 0x0000FF00) >> 8) as u8,
            ((a & 0x00FF0000) >> 16) as u8,
            ((a & 0xFF000000) >> 24) as u8,
            ((b & 0x00FF0000) >> 16) as u8,
            ((b & 0xFF000000) >> 24) as u8,
            (b & 0x000000FF) as u8,
            ((b & 0x0000FF00) >> 8) as u8,
            ((c & 0xFF000000) >> 24) as u8,
            ((c & 0x00FF0000) >> 16) as u8,
            ((c & 0x0000FF00) >> 8) as u8,
            (c & 0x000000FF) as u8,
            ((d & 0xFF000000) >> 24) as u8,
            ((d & 0x00FF0000) >> 16) as u8,
            ((d & 0x0000FF00) >> 8) as u8,
            (d & 0x000000FF) as u8,
        ]
    }
    #[cfg(not(target_os = "windows"))]
    {
        [
            ((a & 0xFF000000) >> 24) as u8,
            ((a & 0x00FF0000) >> 16) as u8,
            ((a & 0x0000FF00) >> 8) as u8,
            (a & 0x000000FF) as u8,
            ((b & 0xFF000000) >> 24) as u8,
            ((b & 0x00FF0000) >> 16) as u8,
            ((b & 0x0000FF00) >> 8) as u8,
            (b & 0x000000FF) as u8,
            ((c & 0xFF000000) >> 24) as u8,
            ((c & 0x00FF0000) >> 16) as u8,
            ((c & 0x0000FF00) >> 8) as u8,
            (c & 0x000000FF) as u8,
            ((d & 0xFF000000) >> 24) as u8,
            ((d & 0x00FF0000) >> 16) as u8,
            ((d & 0x0000FF00) >> 8) as u8,
            (d & 0x000000FF) as u8,
        ]
    }
}

fn assert_iid(name: &str, actual: TUID, a: u32, b: u32, c: u32, d: u32) {
    let expected = iid_bytes(a, b, c, d);
    let actual_bytes: [u8; 16] = actual.map(|x| x as u8);
    assert_eq!(
        actual_bytes, expected,
        "o IID do {name} byte a byte (o último byte do IAudioProcessor \
         tem de ser 0x3D, não 0x3F — o bug do vibez)"
    );
}

#[test]
fn iids_match_the_sdk_byte_for_byte() {
    // Os valores são os `DECLARE_CLASS_IID` do SDK VST3 3.8.0
    // (`pluginterfaces/vst/ivstaudioprocessor.h`, `ivstcomponent.h`,
    // `ivsteditcontroller.h`, `pluginterfaces/base/ipluginbase.h`).
    assert_iid(
        "IAudioProcessor",
        IAudioProcessor::IID.map(|b| b as i8),
        0x42043F99,
        0xB7DA453C,
        0xA569E79D,
        0x9AAEC33D,
    );
    assert_iid(
        "IComponent",
        IComponent::IID.map(|b| b as i8),
        0xE831FF31,
        0xF2D54301,
        0x928EBBEE,
        0x25697802,
    );
    assert_iid(
        "IEditController",
        IEditController::IID.map(|b| b as i8),
        0xDCD7BBE3,
        0x7742448D,
        0xA874AACC,
        0x979C759E,
    );
    assert_iid(
        "IPluginFactory",
        IPluginFactory::IID.map(|b| b as i8),
        0x7A4D811C,
        0x52114A1F,
        0xAED9D2EE,
        0x0B43BF9F,
    );
    assert_iid(
        "IPluginBase",
        IPluginBase::IID.map(|b| b as i8),
        0x22888DDB,
        0x156E45AE,
        0x8358B348,
        0x08190625,
    );
    assert_iid(
        "IPlugView",
        IPlugView::IID.map(|b| b as i8),
        0x5BC32507,
        0xD06049EA,
        0xA6151B52,
        0x2B755B29,
    );
    assert_iid(
        "IHostApplication",
        IHostApplication::IID.map(|b| b as i8),
        0x58E595CC,
        0xDB2D4969,
        0x8B6AAF8C,
        0x36A664E5,
    );
}
