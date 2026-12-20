-- An alias of an enumeration literal needs a signature (LRM 6.6.3). Name
-- resolution reports a bare alias (DT0218); one with a subtype indication
-- is left to the type stage (DT0313).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.color : enumeration (red, green)
-- CHECK-NEXT: implicit "=" [work.p.color, work.p.color return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.color, work.p.color return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.color, work.p.color return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.color, work.p.color return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.color, work.p.color return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.color, work.p.color return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.color, work.p.color return work.p.color]
-- CHECK-NEXT: implicit maximum [work.p.color, work.p.color return work.p.color]
-- CHECK-NEXT: implicit to_string [work.p.color return std.standard.string]
-- CHECK-NEXT: literal work.p.red : work.p.color
-- CHECK-NEXT: literal work.p.green : work.p.color
-- CHECK-NEXT: alias work.p.r : untyped (not-a-type)
-- CHECK-NEXT: alias work.p.s : untyped (not-a-type)
-- CHECK-NEXT: t.vhd:51..52: error[DT0218]: alias r of literal red needs a signature
-- CHECK-NEXT: t.vhd:82..87: error[DT0313]: an alias of an enumeration literal needs a signature
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type color is (red, green);
  alias r is red;
  alias s : color is green;
end;
