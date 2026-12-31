use crate::{Change, Item, apply, dom::*, matching, totals};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

thread_local! {
    static ITEMS: RefCell<Vec<Item>> = RefCell::new(load("items",Vec::new()));
}

fn row(item: &Item) -> String {
    let id = item.id;
    let (warning, class) = if item.low() {
        (r#" <span class="pill low">Sắp hết</span>"#, "low")
    } else {
        ("", "")
    };
    format!(
        r#"<tr><td><b>{}</b>{warning}</td>
        <td><button class="btn sm" aria-label="Bớt một" data-dec="{id}">−</button> <b class="{class}">{}</b> <button class="btn sm" aria-label="Thêm một" data-inc="{id}">+</button></td>
        <td>{}</td><td>{}</td><td><button class="btn sm danger" aria-label="Xóa mặt hàng" data-del="{id}">✕</button></td></tr>"#,
        escape(&item.name),
        item.qty,
        vnd(item.cost),
        vnd(item.value())
    )
}

fn render() {
    ITEMS.with_borrow(|items| {
        let (qty, value_total) = totals(items);
        text("s-items",items.len().to_string());
        text("s-qty",fmt(qty,0));
        text("s-val",vnd(value_total));
        let view = matching(items,&value("search"));
        if view.is_empty() {
            let msg=if items.is_empty(){"Kho đang trống — thêm mặt hàng đầu tiên ở trên nhé!"} else {"Không tìm thấy hàng nào."};
            html("list",format!(r#"<div class="empty">{msg}</div>"#));
        } else {
            let rows:String = view.into_iter().map(row).collect();
            html("list",format!(r#"<div style="overflow-x:auto"><table><thead><tr><th>Hàng</th><th>Số lượng</th><th>Giá nhập</th><th>Giá trị</th><th></th></tr></thead><tbody>{rows}</tbody></table></div>"#));
        }
    });
}

fn add_item() {
    let name = value("name").trim().to_owned();
    if name.is_empty() {
        toast("Nhập tên hàng trước đã");
        return;
    }
    ITEMS.with_borrow_mut(|items| {
        let id = new_id(items.iter().map(|i| i.id));
        items.push(Item {
            id,
            name,
            qty: num("qty").max(0.),
            cost: num("cost").max(0.),
            min: num("min").max(0.),
        });
        save("items", items);
    });
    set_value("name", "");
    set_value("qty", "1");
    set_value("cost", "0");
    render();
    toast("Đã thêm vào kho");
}

#[wasm_bindgen(start)]
pub fn start() {
    on("btn-add", "click", |_| add_item());
    on("name", "keydown", |event| {
        if event.unchecked_ref::<web_sys::KeyboardEvent>().key() == "Enter" {
            add_item();
        }
    });
    on("search", "input", |_| render());
    on("list", "click", |event| {
        for (key, action) in [
            ("del", Change::Delete),
            ("inc", Change::Add),
            ("dec", Change::Subtract),
        ] {
            if let Some(id) = data(&event, key).and_then(|s| s.parse::<u64>().ok()) {
                ITEMS.with_borrow_mut(|items| {
                    apply(items, id, action);
                    save("items", items);
                });
                if key == "del" {
                    toast("Đã xóa mặt hàng");
                }
                render();
                break;
            }
        }
    });
    render();
}
