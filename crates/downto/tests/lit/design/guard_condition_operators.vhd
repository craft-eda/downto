-- The operators of a guard condition are those visible before the block, too:
-- that of block operators is the predefined one, and that of block other the
-- function of the block around it (LRM 11.2, 12.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.top(a)
-- CHECK: type 0: t = work.top(a).t enumeration (x, y) range x to y
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 3: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 4: work.top(a).t enumeration (x, y) range x to y
-- CHECK-NEXT: type 5: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: signal s : type 0, unresolved at
-- CHECK-NEXT: signal u : type 0, unresolved at
-- CHECK-NEXT: signal q : type 1, unresolved at
-- CHECK-NEXT: block 1 outer in 0: block guarded by (s = u) : type 2 at
-- CHECK-NEXT: signal guard : type 2, unresolved at
-- CHECK-NEXT: signal s : type 1, unresolved at
-- CHECK-NEXT: block 2 inner in 1: block guarded by guard at
-- CHECK-NEXT: signal guard : type 2, unresolved at
-- CHECK-NEXT: block 3 other in 2: block guarded by ((s = '1') and subprogram 0(u, x)) : type 2 at
-- CHECK-NEXT: signal guard : type 2, unresolved at
-- CHECK-NEXT: block 4 operators in 1: block guarded by (u = y) : type 2 at
-- CHECK-NEXT: signal guard : type 2, unresolved at
-- CHECK-NEXT: signal u : type 1, unresolved at
-- CHECK-NEXT: process in block 2: assignment on guard at
-- CHECK-NEXT: if guard
-- CHECK-NEXT: q <= '1'
-- CHECK-NEXT: subprogram 0: function work.top(a).outer.inner."="[work.top(a).t, work.top(a).t return std.standard.boolean] return type 5 in block 2 at
-- CHECK-NEXT: parameter l : constant in type 0 at
-- CHECK-NEXT: parameter r : constant in type 0 at
-- CHECK-NEXT: return value false
-- FILE: t.vhd
entity top is
end entity;
architecture a of top is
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
