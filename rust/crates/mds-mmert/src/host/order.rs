//! モデル本体を選ぶ順序と、MMEffect が描画中の物体を引く番号。
use mds_formats::pmm::Pmm;
use std::collections::HashMap;

pub(super) struct DrawOrder {
    pub number: i32,
    pub owner: Option<usize>,
    pub foreground: bool,
}

pub(super) fn draw_order(pmm: &Pmm) -> Vec<DrawOrder> {
    let split = pmm.physics.accessory_render_order;
    let base = split.min(pmm.accessories.len() as i32);
    let models = pmm.models.iter().map(|m| {
        let id = base + i32::from(m.selection.combo_index);
        (id, m.slot, m.selection.combo_index)
    });
    let accessories = pmm.accessories.iter().map(|a| {
        let n = i32::from(a.order);
        let id = if n < split {
            -n - 1
        } else {
            n + 1 + pmm.models.len() as i32
        };
        (id, a.slot, a.order)
    });
    // ExpGetCurrentObject の 0 は対象なし。MmeHost はモデル、アクセサリーの順に
    // slot の小さいものから登録し、同じ番号の登録先を後の物体で上書きする。
    let objects: Vec<_> = models.chain(accessories).collect();
    let mut owners = HashMap::with_capacity(objects.len());
    let mut first = [[u8::MAX; 255]; 2];
    for (o, &(id, slot, number)) in objects.iter().enumerate() {
        if id != 0 {
            let key = (o >= pmm.models.len(), slot, o);
            let entry = owners.entry(id).or_insert(key);
            *entry = (*entry).max(key);
        }
        let slots = &mut first[usize::from(o >= pmm.models.len())];
        if let Some(s) = slots.get_mut(usize::from(number)) {
            *s = (*s).min(slot);
        }
    }
    objects
        .into_iter()
        .enumerate()
        .map(|(o, (id, slot, number))| {
            let slots = &first[usize::from(o >= pmm.models.len())];
            DrawOrder {
                number: id.saturating_abs(),
                owner: owners.get(&id).map(|&(_, _, owner)| owner),
                // 本体は種類ごとに 0..255 の各番号で先頭 slot だけを描く。
                // zplot とアクセサリーの地面影は別途、全 slot を走査する。
                foreground: slots.get(usize::from(number)) == Some(&slot),
            }
        })
        .collect()
}
