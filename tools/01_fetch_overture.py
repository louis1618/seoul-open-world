"""Overture Maps 원본을 서울–인천공항 범위로 잘라 받는다. 사용: 01_fetch_overture.py <출력폴더> <주제/유형>..."""
import sys, time, os
import pyarrow.dataset as ds, pyarrow.fs as fs, pyarrow.parquet as pq, pyarrow.compute as pc
REL = "overturemaps-us-west-2/release/2026-12-16.0/"
W, S, E, N = 126.34, 37.38, 127.24, 37.74
COLS = {
 "buildings/building": ["id","names","sources","height","min_height","num_floors","class","subtype","is_underground","roof_shape","facade_color","roof_color","has_parts","geometry","bbox"],
 "buildings/building_part": ["id","building_id","height","min_height","num_floors","roof_shape","facade_color","geometry","bbox"],
 "transportation/segment": ["id","sources","names","subtype","class","subclass","road_surface","road_flags","rail_flags","width_rules","level_rules","access_restrictions","speed_limits","connectors","geometry","bbox"],
 "transportation/connector": ["id","geometry","bbox"],
}
out = sys.argv[1]; os.makedirs(out, exist_ok=True)
s3 = fs.S3FileSystem(anonymous=True, region="us-west-2")
for item in sys.argv[2:]:
    t = time.time(); th, ty = item.split("/")
    d = ds.dataset(f"{REL}theme={th}/type={ty}/", filesystem=s3)
    b = lambda k: pc.field("bbox", k)
    f = (b("xmax") > W) & (b("xmin") < E) & (b("ymax") > S) & (b("ymin") < N)
    cols = [c for c in COLS.get(item, d.schema.names) if c in d.schema.names]
    tb = d.to_table(filter=f, columns=cols)
    pq.write_table(tb, f"{out}/{ty}.parquet")
    print(item, tb.num_rows, f"{time.time()-t:.0f}s", flush=True)
