-- A generic type is visible to later generics and ports in the same entity
-- header (LRM 6.5.3, 12.3).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 44..45 t -> work.e.t@generic-type
-- CHECK-NEXT: 71..72 t -> work.e.t@generic-type
-- CHECK-NEXT: 81..88 boolean -> std.standard.boolean@type
-- CHECK-NEXT: 106..107 t -> work.e.t@generic-type
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
  generic (
    type t;
    c : t;
    function eq (l, r : t) return boolean);
  port (x : in t);
end entity;
