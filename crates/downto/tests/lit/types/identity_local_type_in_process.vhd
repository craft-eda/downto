-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: type work.e(a).process#1.local : enumeration (x, y)
-- CHECK-NEXT: implicit "=" [work.e(a).process#1.local, work.e(a).process#1.local return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.e(a).process#1.local, work.e(a).process#1.local return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.e(a).process#1.local, work.e(a).process#1.local return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.e(a).process#1.local, work.e(a).process#1.local return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.e(a).process#1.local, work.e(a).process#1.local return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.e(a).process#1.local, work.e(a).process#1.local return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.e(a).process#1.local, work.e(a).process#1.local return work.e(a).process#1.local]
-- CHECK-NEXT: implicit maximum [work.e(a).process#1.local, work.e(a).process#1.local return work.e(a).process#1.local]
-- CHECK-NEXT: implicit to_string [work.e(a).process#1.local return std.standard.string]
-- CHECK-NEXT: literal work.e(a).process#1.x : work.e(a).process#1.local
-- CHECK-NEXT: literal work.e(a).process#1.y : work.e(a).process#1.local
-- CHECK-NEXT: variable work.e(a).process#1.v : work.e(a).process#1.local
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
begin
  process
    type local is (x, y);
    variable v : local;
  begin
    wait;
  end process;
end;
