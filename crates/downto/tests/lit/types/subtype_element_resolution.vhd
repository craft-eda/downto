-- A parenthesized resolution indication resolves the element subtype of an
-- array (LRM 6.3).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.wire : enumeration ('0', '1', 'Z')
-- CHECK-NEXT: implicit "=" [work.p.wire, work.p.wire return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.wire, work.p.wire return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.wire, work.p.wire return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.wire, work.p.wire return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.wire, work.p.wire return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.wire, work.p.wire return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.wire, work.p.wire return work.p.wire]
-- CHECK-NEXT: implicit maximum [work.p.wire, work.p.wire return work.p.wire]
-- CHECK-NEXT: implicit to_string [work.p.wire return std.standard.string]
-- CHECK-NEXT: literal work.p.'0' : work.p.wire
-- CHECK-NEXT: literal work.p.'1' : work.p.wire
-- CHECK-NEXT: literal work.p.'Z' : work.p.wire
-- CHECK-NEXT: type work.p.wires : array (std.standard.natural (base std.standard.integer) range <>) of work.p.wire
-- CHECK-NEXT: implicit "=" [work.p.wires, work.p.wires return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.wires, work.p.wires return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.wires, work.p.wires return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.wires, work.p.wires return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.wires, work.p.wires return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.wires, work.p.wires return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.p.wires, work.p.wires return work.p.wires]
-- CHECK-NEXT: implicit "&" [work.p.wires, work.p.wire return work.p.wires]
-- CHECK-NEXT: implicit "&" [work.p.wire, work.p.wires return work.p.wires]
-- CHECK-NEXT: implicit "&" [work.p.wire, work.p.wire return work.p.wires]
-- CHECK-NEXT: implicit minimum [work.p.wires, work.p.wires return work.p.wires]
-- CHECK-NEXT: implicit maximum [work.p.wires, work.p.wires return work.p.wires]
-- CHECK-NEXT: implicit minimum [work.p.wires return work.p.wire]
-- CHECK-NEXT: implicit maximum [work.p.wires return work.p.wire]
-- CHECK-NEXT: implicit to_string [work.p.wires return std.standard.string]
-- CHECK-NEXT: function work.p.resolve : [work.p.wires return work.p.wire]
-- CHECK-NEXT: parameter work.p.resolve.v : work.p.wires
-- CHECK-NEXT: subtype work.p.resolved_wires : (work.p.resolve) work.p.wires
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type wire is ('0', '1', 'Z');
  type wires is array (natural range <>) of wire;
  function resolve(v : wires) return wire;
  subtype resolved_wires is (resolve) wires;
end;
