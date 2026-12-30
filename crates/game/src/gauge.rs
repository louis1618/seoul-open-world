//! 성능 재기 (`--features gauge`, `SEOUL_GAUGE=파일`): 프레임마다 CPU 시간이 어디로 가는지, 단계마다 삼각형과 화소를 얼마나 그리는지 적는다.
//! 그래픽 카드가 없는 곳에서도 그리기 횟수와 삼각형, 칠한 화소의 수는 PC와 같다.
use bevy::{diagnostic::*, log::{BoxedLayer, tracing::{Subscriber, field::{Field, Visit}, span}, tracing_subscriber::{Layer, layer::Context, registry::LookupSpan}}, prelude::*, render::diagnostic::{MeshAllocatorDiagnosticPlugin, RenderDiagnosticsPlugin}};
use std::{cell::RefCell, collections::HashMap, fmt::Write, sync::Mutex, sync::atomic::{AtomicBool, Ordering}, time::Instant};

static ON: AtomicBool = AtomicBool::new(false);
#[derive(Default, Clone, Copy)]
struct Sum {
    all: f64,
    own: f64,
    top: f64,
    n: u32,
}
static SUMS: Mutex<Option<HashMap<String, Sum>>> = Mutex::new(None);
thread_local!(static STACK: RefCell<Vec<(u64, Instant, f64)>> = const { RefCell::new(vec![]) });
struct Name(String);
struct Grab(String);
impl Visit for Grab {
    fn record_debug(&mut self, f: &Field, v: &dyn std::fmt::Debug) {
        if matches!(f.name(), "name" | "message") {
            let _ = write!(self.0, " {v:?}");
        }
    }
    fn record_str(&mut self, f: &Field, v: &str) {
        if matches!(f.name(), "name" | "message") {
            let _ = write!(self.0, " {v}");
        }
    }
}
struct Clock;
impl<S: Subscriber + for<'a> LookupSpan<'a>> Layer<S> for Clock {
    fn on_new_span(&self, a: &span::Attributes<'_>, id: &span::Id, c: Context<'_, S>) {
        let mut g = Grab(a.metadata().name().into());
        a.record(&mut g);
        if let Some(s) = c.span(id) {
            s.extensions_mut().insert(Name(g.0));
        }
    }
    fn on_enter(&self, id: &span::Id, _: Context<'_, S>) {
        STACK.with(|s| s.borrow_mut().push((id.into_u64(), Instant::now(), 0.0)));
    }
    fn on_exit(&self, id: &span::Id, c: Context<'_, S>) {
        let Some((_, t, inner)) = STACK.with(|s| { let mut s = s.borrow_mut(); (s.last()?.0 == id.into_u64()).then(|| s.pop()).flatten() }) else { return };
        let d = t.elapsed().as_secs_f64() * 1000.0;
        STACK.with(|s| if let Some(p) = s.borrow_mut().last_mut() { p.2 += d });
        if !ON.load(Ordering::Relaxed) {
            return;
        }
        let Some(s) = c.span(id) else { return };
        let e = s.extensions();
        let Some(n) = e.get::<Name>() else { return };
        let mut m = SUMS.lock().unwrap();
        let mut add = |k: String| {
            let q = m.get_or_insert_default().entry(k).or_default();
            (q.all, q.own, q.top, q.n) = (q.all + d, q.own + d - inner, q.top.max(d), q.n + 1);
        };
        // 잘게 나뉜 호출은 어디서 불렀는지도 적는다
        if matches!(n.0.as_str(), "Queue::write_buffer" | "Device::create_bind_group" | "Device::create_buffer") && let Some(p) = s.parent() && let Some(p) = p.extensions().get::<Name>() {
            add(format!("{} < {}", n.0, p.0));
        }
        add(n.0.clone());
    }
}
pub fn layer(_: &mut App) -> Option<BoxedLayer> {
    file().map(|_| Box::new(Clock) as BoxedLayer)
}
pub fn file() -> Option<String> {
    std::env::var("SEOUL_GAUGE").ok()
}
#[derive(Resource, Default)]
pub struct Gauge {
    from: Option<Instant>,
    frames: u32,
    passes: HashMap<String, (f64, u32)>,
    census: String,
}
/// 모양마다 (삼각형, 꼭짓점). 그래픽 메모리로 넘어가면 셀 수 없어 들어올 때 적어 둔다
#[derive(Resource, Default)]
struct Sizes(HashMap<AssetId<Mesh>, (usize, usize)>);
fn weigh(mut e: MessageReader<AssetEvent<Mesh>>, m: Res<Assets<Mesh>>, mut s: ResMut<Sizes>) {
    for e in e.read() {
        if let AssetEvent::Added { id } | AssetEvent::Modified { id } = e && let Some(m) = m.get(*id) && let Ok(v) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (m.indices().map_or(m.count_vertices(), |i| i.len()) / 3, m.count_vertices()))) {
            s.0.insert(*id, v);
        }
    }
}
/// 재질마다 화면과 그림자 네 겹에 들어가는 물체와 삼각형의 수
fn census(w: &mut World) {
    if !ON.load(Ordering::Relaxed) || w.resource::<Gauge>().frames != 8 {
        return;
    }
    type Row = [(usize, usize); 6];
    let mut all: HashMap<String, Row> = HashMap::new();
    let kind = |w: &World, e: Entity| w.inspect_entity(e).ok().and_then(|c| c.map(|c| c.1.name().to_string()).find(|n| n.contains("MeshMaterial3d<"))).unwrap_or("?".into());
    let mut lists: Vec<(usize, Vec<Entity>)> = vec![];
    let mut q = w.query::<(Entity, &Mesh3d)>();
    lists.push((0, q.iter(w).map(|v| v.0).collect()));
    let mut q = w.query::<(&Camera, &bevy::camera::visibility::VisibleEntities)>();
    if let Some((_, v)) = q.iter(w).filter(|q| q.0.is_active).max_by_key(|q| q.1.entities.values().map(|v| v.len()).sum::<usize>()) { lists.push((1, v.entities.values().flatten().copied().collect())); }
    let mut q = w.query::<&bevy::camera::visibility::CascadesVisibleEntities>();
    for c in q.iter(w) { for v in c.entities.values() { for (i, v) in v.iter().enumerate().take(4) { lists.push((2 + i, v.entities.clone())); } } }
    for (i, l) in lists {
        for e in l {
            let Some(m) = w.get::<Mesh3d>(e) else { continue };
            let n = w.resource::<Sizes>().0.get(&m.0.id()).copied().unwrap_or_default();
            let k = kind(w, e);
            for k in [k, "모두".into()] { let r = &mut all.entry(k).or_default()[i]; (r.0, r.1) = (r.0 + 1, r.1 + n.0); }
        }
    }
    let mut v: Vec<_> = all.into_iter().collect();
    v.sort_by_key(|v| std::cmp::Reverse(v.1[1..].iter().map(|r| r.1).sum::<usize>()));
    let mut o = format!("{:<44} {}\n", "재질 (물체 수 / 삼각형 만)", ["모두", "화면", "그림자1", "그림자2", "그림자3", "그림자4"].map(|n| format!("{n:>14}")).join(""));
    for (k, r) in v { let short = k.rsplit("::").next().unwrap_or(&k).trim_end_matches('>').to_string(); let _ = writeln!(o, "{short:<44} {}", r.map(|r| format!("{:>6}/{:>7.1}", r.0, r.1 as f64 / 1e4)).join(" ")); }
    w.resource_mut::<Gauge>().census = o;
}
impl Gauge {
    pub fn start(&mut self) {
        *SUMS.lock().unwrap() = None;
        *self = Gauge { from: Some(Instant::now()), ..default() };
        ON.store(true, Ordering::Relaxed);
    }
    pub fn stop(&mut self, name: &str, world: String) {
        ON.store(false, Ordering::Relaxed);
        let n = self.frames.max(1) as f64;
        let mut o = format!("\n#### {name}: {} 프레임, 프레임당 {:.1} ms\n{world}\n{}\n", self.frames, self.from.unwrap().elapsed().as_secs_f64() * 1000.0 / n, self.census);
        let mut p: Vec<_> = self.passes.iter().collect();
        p.sort_by(|a, b| a.0.cmp(b.0));
        let mut rows: HashMap<&str, [f64; 6]> = HashMap::new();
        for (k, (v, c)) in p {
            let (path, f) = k.rsplit_once('/').unwrap_or(("", k));
            let i = ["elapsed_cpu", "elapsed_gpu", "vertex_shader_invocations", "clipper_primitives_out", "fragment_shader_invocations", "compute_shader_invocations"].iter().position(|q| *q == f);
            if let Some(i) = i { rows.entry(path).or_default()[i] = v / *c as f64 } else { let _ = writeln!(o, "{k} {:.0}", v / *c as f64); }
        }
        let mut rows: Vec<_> = rows.into_iter().collect();
        rows.sort_by(|a, b| a.0.cmp(b.0));
        let _ = writeln!(o, "{:<64} {:>8} {:>9} {:>9} {:>9} {:>9}", "그리는 단계", "cpu ms", "gpu ms", "꼭짓점만", "삼각형만", "화소만");
        for (k, r) in rows {
            let _ = writeln!(o, "{:<64} {:>8.2} {:>9.1} {:>9.1} {:>9.1} {:>9.1}", k.trim_start_matches("render/"), r[0], r[1], r[2] / 1e4, r[3] / 1e4, r[4] / 1e4);
        }
        let m = SUMS.lock().unwrap().take().unwrap_or_default();
        for (title, by) in [("통째로 걸린 시간", 0), ("제 몫", 1)] {
            let mut v: Vec<_> = m.iter().collect();
            v.sort_by(|a, b| if by == 0 { b.1.all.total_cmp(&a.1.all) } else { b.1.own.total_cmp(&a.1.own) });
            let _ = writeln!(o, "-- {title} (프레임당 ms, 가장 길 때, 횟수)");
            for (k, s) in v.into_iter().take(if by == 0 { 60 } else { 70 }) {
                let _ = writeln!(o, "{:>8.3} {:>8.2} {:>6.1}  {}", if by == 0 { s.all } else { s.own } / n, s.top, s.n as f64 / n, k.chars().take(150).collect::<String>());
            }
        }
        use std::io::Write as _;
        if let Some(f) = file() {
            let _ = std::fs::OpenOptions::new().create(true).append(true).open(f).and_then(|mut f| f.write_all(o.as_bytes()));
        }
    }
}
fn collect(mut g: ResMut<Gauge>, d: Res<DiagnosticsStore>) {
    if !ON.load(Ordering::Relaxed) {
        return;
    }
    g.frames += 1;
    if g.frames < 5 {
        return;
    }
    for q in d.iter() {
        if let Some(v) = q.value() {
            let e = g.passes.entry(q.path().as_str().into()).or_default();
            (e.0, e.1) = (e.0 + v, e.1 + 1);
        }
    }
}
pub struct GaugePlugin;
impl Plugin for GaugePlugin {
    fn build(&self, app: &mut App) {
        if file().is_some() {
            app.init_resource::<Gauge>().init_resource::<Sizes>().add_plugins((RenderDiagnosticsPlugin, MeshAllocatorDiagnosticPlugin)).add_systems(Last, (weigh, collect, census).chain());
        }
    }
}
