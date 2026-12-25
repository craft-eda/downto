-- Eight instances of the package before in each of five generic packages, each
-- with an actual of its own: past 16,384 different ones, they are not checked,
-- and a warning says so. Each still has the values static evaluation gives, as
-- i7.c = 8 + 7 (LRM 4.9).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic g : natural = 1
-- CHECK-NEXT:   constant r : natural = 1
-- CHECK-NEXT:   constant s : natural = 15
-- CHECK-NEXT: t.vhd:2904..2911: warning[DT0408]: evaluation stopped: this package instance holds more than 16384 different instances, and those past them are not checked and have static values only
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g0 is
  generic (z : natural);
  constant c : natural := z;
end package;
package g1 is
  generic (z : natural);
  package i0 is new work.g0 generic map (z => 8 * z + 0);
  package i1 is new work.g0 generic map (z => 8 * z + 1);
  package i2 is new work.g0 generic map (z => 8 * z + 2);
  package i3 is new work.g0 generic map (z => 8 * z + 3);
  package i4 is new work.g0 generic map (z => 8 * z + 4);
  package i5 is new work.g0 generic map (z => 8 * z + 5);
  package i6 is new work.g0 generic map (z => 8 * z + 6);
  package i7 is new work.g0 generic map (z => 8 * z + 7);
  constant c : natural := z;
end package;
package g2 is
  generic (z : natural);
  package i0 is new work.g1 generic map (z => 8 * z + 0);
  package i1 is new work.g1 generic map (z => 8 * z + 1);
  package i2 is new work.g1 generic map (z => 8 * z + 2);
  package i3 is new work.g1 generic map (z => 8 * z + 3);
  package i4 is new work.g1 generic map (z => 8 * z + 4);
  package i5 is new work.g1 generic map (z => 8 * z + 5);
  package i6 is new work.g1 generic map (z => 8 * z + 6);
  package i7 is new work.g1 generic map (z => 8 * z + 7);
  constant c : natural := z;
end package;
package g3 is
  generic (z : natural);
  package i0 is new work.g2 generic map (z => 8 * z + 0);
  package i1 is new work.g2 generic map (z => 8 * z + 1);
  package i2 is new work.g2 generic map (z => 8 * z + 2);
  package i3 is new work.g2 generic map (z => 8 * z + 3);
  package i4 is new work.g2 generic map (z => 8 * z + 4);
  package i5 is new work.g2 generic map (z => 8 * z + 5);
  package i6 is new work.g2 generic map (z => 8 * z + 6);
  package i7 is new work.g2 generic map (z => 8 * z + 7);
  constant c : natural := z;
end package;
package g4 is
  generic (z : natural);
  package i0 is new work.g3 generic map (z => 8 * z + 0);
  package i1 is new work.g3 generic map (z => 8 * z + 1);
  package i2 is new work.g3 generic map (z => 8 * z + 2);
  package i3 is new work.g3 generic map (z => 8 * z + 3);
  package i4 is new work.g3 generic map (z => 8 * z + 4);
  package i5 is new work.g3 generic map (z => 8 * z + 5);
  package i6 is new work.g3 generic map (z => 8 * z + 6);
  package i7 is new work.g3 generic map (z => 8 * z + 7);
  constant c : natural := z;
end package;
package g5 is
  generic (z : natural);
  package i0 is new work.g4 generic map (z => 8 * z + 0);
  package i1 is new work.g4 generic map (z => 8 * z + 1);
  package i2 is new work.g4 generic map (z => 8 * z + 2);
  package i3 is new work.g4 generic map (z => 8 * z + 3);
  package i4 is new work.g4 generic map (z => 8 * z + 4);
  package i5 is new work.g4 generic map (z => 8 * z + 5);
  package i6 is new work.g4 generic map (z => 8 * z + 6);
  package i7 is new work.g4 generic map (z => 8 * z + 7);
  constant c : natural := z;
end package;
entity top is generic (g : natural := 1); end entity;
architecture a of top is
  package i is new work.g5 generic map (z => 1);
  constant r : natural := i.c;
  constant s : natural := i.i7.c;
begin
end architecture;
