-- The names in a guard condition are those visible before the block, for it
-- stands before everything the block declares: the signal GUARD of the block
-- around, and an outer port the block declares a signal or port of the same
-- name as (DS-6, DS-9, LRM 11.2, 12.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 2: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 4: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: port en : in type 0, unresolved at
-- CHECK-NEXT: port a : in type 0, unresolved at
-- CHECK-NEXT: port c : in type 0, unresolved at
-- CHECK-NEXT: port y : in type 0, unresolved at
-- CHECK-NEXT: port z : in type 1, unresolved at
-- CHECK-NEXT: signal q : type 0, unresolved at
-- CHECK-NEXT: signal r : type 0, unresolved at
-- CHECK-NEXT: block 1 bl in 0: block guarded by (en = '1') : type 3 at
-- CHECK-NEXT: signal guard : type 3, unresolved at
-- CHECK-NEXT: block 2 nb in 1: block guarded by ((c = '1') and guard) : type 3 at
-- CHECK-NEXT: signal guard : type 3, unresolved at
-- CHECK-NEXT: block 3 own in 0: block guarded by (y = '1') : type 3 at
-- CHECK-NEXT: signal guard : type 3, unresolved at
-- CHECK-NEXT: signal y : type 0, unresolved at
-- CHECK-NEXT: block 4 hp in 0: block guarded by (z = 1) : type 3 at
-- CHECK-NEXT: port z : in type 0, unresolved at
-- CHECK-NEXT: port 0 => a
-- CHECK-NEXT: signal guard : type 3, unresolved at
-- CHECK-NEXT: process in block 2: assignment on a, guard at
-- CHECK-NEXT: if guard
-- CHECK-NEXT: q <= a
-- CHECK-NEXT: process in block 3: assignment on a, guard at
-- CHECK-NEXT: if guard
-- CHECK-NEXT: y <= a
-- CHECK-NEXT: process in block 4: assignment on z, guard at
-- CHECK-NEXT: if guard
-- CHECK-NEXT: r <= z
-- FILE: t.vhd
entity top is
  port (en, a, c, y : in bit; z : in integer);
end entity;
architecture rtl of top is
  signal q, r : bit;
begin
  bl : block (en = '1') is
  begin
    nb : block (c = '1' and guard) is
    begin
      q <= guarded a;
    end block;
  end block;
  own : block (y = '1') is
    signal y : bit;
  begin
    y <= guarded a;
  end block;
  hp : block (z = 1) is
    port (z : in bit);
    port map (z => a);
  begin
    r <= guarded z;
  end block;
end architecture;
