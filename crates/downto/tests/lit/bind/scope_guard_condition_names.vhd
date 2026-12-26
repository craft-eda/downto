-- The names of a guard condition are those visible before the block: GUARD
-- is that of the block around, and a signal the block declares is not meant
-- (LRM 11.2, 12.3).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 83..84 t -> work.e(a).t@type
-- CHECK-NEXT: 99..102 bit -> std.standard.bit@type
-- CHECK-NEXT: 127..128 s -> work.e(a).s@signal
-- CHECK-NEXT: 131..132 u -> work.e(a).u@signal
-- CHECK-NEXT: 149..152 bit -> std.standard.bit@type
-- CHECK-NEXT: 181..186 guard -> work.e(a).outer.guard@guard
-- CHECK-NEXT: 215..216 t -> work.e(a).t@type
-- CHECK-NEXT: 225..232 boolean -> std.standard.boolean@type
-- CHECK-NEXT: 263..268 false -> std.standard.false@literal
-- CHECK-NEXT: 306..307 q -> work.e(a).q@signal
-- CHECK-NEXT: 319..322 '1' -> overloaded(2)
-- CHECK-NEXT: 345..346 s -> work.e(a).outer.s@signal
-- CHECK-NEXT: 349..352 '1' -> overloaded(2)
-- CHECK-NEXT: 357..358 u -> work.e(a).u@signal
-- CHECK-NEXT: 361..362 x -> work.e(a).x@literal
-- CHECK-NEXT: 431..432 u -> work.e(a).u@signal
-- CHECK-NEXT: 435..436 y -> work.e(a).y@literal
-- CHECK-NEXT: 465..466 t -> work.e(a).t@type
-- CHECK-NEXT: 475..482 boolean -> std.standard.boolean@type
-- CHECK-NEXT: 513..518 false -> std.standard.false@literal
-- CHECK-NEXT: 557..560 bit -> std.standard.bit@type
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  type t is (x, y);
  signal s, u : t;
  signal q : bit;
begin
  outer : block (s = u)
    signal s : bit;
  begin
    inner : block (guard)
      function "=" (l, r : t) return boolean is
      begin
        return false;
      end function;
    begin
      q <= guarded '1';
      other : block (s = '1' and u = x)
      begin
      end block;
    end block;
    operators : block (u = y)
      function "=" (l, r : t) return boolean is
      begin
        return false;
      end function;
      signal u : bit;
    begin
    end block;
  end block;
end architecture;
