-- A discrete range whose bounds only expression typing can type, such as
-- a bound with an element of a record constant, gives the index subtype of
-- the array type, and indexed names and slices of the type, in the same
-- unit and in another, are typed with it (LRM 5.3.2.2, 8.4, 8.5).
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 261..277 0 to g.lines - 1 : std.standard.integer range
-- CHECK-NEXT: 261..262 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 266..277 g.lines - 1 : std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 266..273 g.lines : std.standard.integer element lines
-- CHECK-NEXT: 266..267 g : work.geo.shape
-- CHECK-NEXT: 276..277 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 293..299 0 to 7 : std.standard.integer range
-- CHECK-NEXT: 293..294 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 298..299 7 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 324..339 0 to g.ways - 1 : std.standard.integer range
-- CHECK-NEXT: 324..325 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 329..339 g.ways - 1 : std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 329..335 g.ways : std.standard.integer element ways
-- CHECK-NEXT: 329..330 g : work.geo.shape
-- CHECK-NEXT: 338..339 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 341..357 0 to g.lines - 1 : std.standard.integer range
-- CHECK-NEXT: 341..342 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 346..357 g.lines - 1 : std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 346..353 g.lines : std.standard.integer element lines
-- CHECK-NEXT: 346..347 g : work.geo.shape
-- CHECK-NEXT: 356..357 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 478..482 t(n) : std.standard.bit_vector index
-- CHECK-NEXT: 478..479 t : work.e(a).tags
-- CHECK-NEXT: 480..481 n : std.standard.integer
-- CHECK-NEXT: 486..491 x"00" : std.standard.bit_vector
-- CHECK-NEXT: 497..504 m(1, n) : std.standard.bit index
-- CHECK-NEXT: 497..498 m : work.e(a).grid
-- CHECK-NEXT: 499..500 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 502..503 n : std.standard.integer
-- CHECK-NEXT: 508..511 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: 517..526 t(0 to 1) : work.e(a).tags slice
-- CHECK-NEXT: 517..518 t : work.e(a).tags
-- CHECK-NEXT: 519..525 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 519..520 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 524..525 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 530..539 t(2 to 3) : work.e(a).tags slice
-- CHECK-NEXT: 530..531 t : work.e(a).tags
-- CHECK-NEXT: 532..538 2 to 3 : std.standard.integer range
-- CHECK-NEXT: 532..533 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 537..538 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 545..549 r(n) : std.standard.bit index
-- CHECK-NEXT: 545..546 r : work.geo.rows
-- CHECK-NEXT: 547..548 n : std.standard.integer
-- CHECK-NEXT: 553..561 r(n + 1) : std.standard.bit index
-- CHECK-NEXT: 553..554 r : work.geo.rows
-- CHECK-NEXT: 555..560 n + 1 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 555..556 n : std.standard.integer
-- CHECK-NEXT: 559..560 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.geo package t.vhd
-- CHECK-NEXT: 103..126 (lines => 4, ways => 2) : work.geo.shape
-- CHECK-NEXT: 113..114 4 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 124..125 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 150..166 0 to g.lines - 1 : std.standard.integer range
-- CHECK-NEXT: 150..151 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 155..166 g.lines - 1 : std.standard.integer via implicit "-" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 155..162 g.lines : std.standard.integer element lines
-- CHECK-NEXT: 155..156 g : work.geo.shape
-- CHECK-NEXT: 165..166 1 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package geo is
  type shape is record
    lines, ways : natural;
  end record;
  constant g : shape := (lines => 4, ways => 2);
  type rows is array (0 to g.lines - 1) of bit;
end;
use work.geo.all;
entity e is
end;
architecture a of e is
  type tags is array (0 to g.lines - 1) of bit_vector(0 to 7);
  type grid is array (0 to g.ways - 1, 0 to g.lines - 1) of bit;
  signal t : tags;
  signal m : grid;
  signal r : rows;
begin
  process
    variable n : natural;
  begin
    t(n) <= x"00";
    m(1, n) <= '1';
    t(0 to 1) <= t(2 to 3);
    r(n) <= r(n + 1);
    wait;
  end process;
end;
