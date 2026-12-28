//! Puts our surface on BMW's layer with BMW's own tool, and takes it away again. Facts: docs/car-log.md.
//! Other surfaces keep their order; we only add and remove our own number.

use std::io;
use std::process::{Command, Stdio};

const TOOL: &str = "/usr/bin/LayerManagerControl";
const LAYER: &str = "0x80000000";
/// Ours. CarPlay uses 0x7ec00001 to 0x7ec00003.
pub const SURFACE: u32 = 0x7ec1_0001;

fn tool(args: &str) -> io::Result<String> {
    let out = Command::new(TOOL).args(args.split(' ')).stdin(Stdio::null()).output().map_err(|e| io::Error::new(e.kind(), format!("{TOOL}: {e}")))?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() { Ok(text) } else { Err(io::Error::other(format!("{TOOL} {args}: {} {text}{}", out.status, String::from_utf8_lossy(&out.stderr)))) }
}

/// "- resolution: x=1280, y=480"
fn size(text: &str) -> Option<(u32, u32)> {
    let number = |key: &str| text.split(key).nth(1)?.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok();
    Some((number("x=")?, number("y=")?))
}

/// "- surface render order: 2126512131(0x7ec00003), 0(0x0),": the first one is on top on this car.
/// `None` when any part of it is not understood, so we never write back a wrong order.
fn order(text: &str) -> Option<Vec<u32>> {
    let line = text.lines().find_map(|l| l.split_once("render order:"))?.1;
    line.split(',').map(str::trim).filter(|p| !p.is_empty()).map(|p| {
        let (decimal, hex) = p.strip_suffix(')')?.split_once("(0x")?;
        let id = u32::from_str_radix(hex, 16).ok()?;
        (decimal.parse() == Ok(id)).then_some(id)
    }).collect()
}

pub fn screen() -> io::Result<(u32, u32)> {
    let text = tool("get screen 0x0")?;
    size(&text).ok_or_else(|| io::Error::other(format!("no screen size in: {text}")))
}

/// Everything on BMW's layer, from top to bottom.
pub fn surfaces() -> io::Result<Vec<u32>> {
    let text = tool(&format!("get layer {LAYER}"))?;
    order(&text).ok_or_else(|| io::Error::other(format!("no surface order in: {text}")))
}

fn set_order(ids: &[u32]) -> io::Result<()> {
    let list: Vec<_> = ids.iter().map(|id| format!("{id:#x}")).collect();
    tool(&format!("set layer {LAYER} render order {}", list.join(",")))?;
    // the tool can report success without having done it
    let now = surfaces()?;
    if now == ids { Ok(()) } else { Err(io::Error::other(format!("asked for the order {ids:x?}, got {now:x?}"))) }
}

pub fn show(width: usize, height: usize) -> io::Result<()> {
    let set = format!("set surface {SURFACE:#x}");
    tool(&format!("{set} visibility 0"))?;
    tool(&format!("{set} source region 0 0 {width} {height}"))?;
    tool(&format!("{set} destination region 0 0 {width} {height}"))?;
    tool(&format!("{set} opacity 1"))?;
    let mut ids = surfaces()?;
    ids.retain(|id| *id != SURFACE);
    ids.insert(0, SURFACE);
    set_order(&ids)?;
    tool(&format!("{set} visibility 1"))?;
    Ok(())
}

pub fn hide() -> io::Result<()> {
    tool(&format!("set surface {SURFACE:#x} visibility 0"))?;
    let mut ids = surfaces()?;
    if ids.contains(&SURFACE) {
        ids.retain(|id| *id != SURFACE);
        set_order(&ids)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn understands_the_layer_tool() {
        assert_eq!(size("screen 0 (0x0)\n- resolution: x=1280, y=480\n- layer render order: 2147483648(0x80000000),\n"), Some((1280, 480)));
        let layer = "layer 2147483648 (0x80000000)\n- visibility: 1\n- surface render order: 2126512131(0x7ec00003), 2126512130(0x7ec00002), 0(0x0),\n- on screen: 0(0x0)\n";
        assert_eq!(order(layer), Some(vec![0x7ec00003, 0x7ec00002, 0]));
        assert_eq!(order("- surface render order: \n"), Some(vec![]));
        for wrong in ["", "- surface render order: 5(0x6),", "- surface render order: what", "- surface render order: 0(0x0), 7ec00003"] {
            assert_eq!(order(wrong), None, "{wrong}");
        }
    }
}
