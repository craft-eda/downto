-- Eight instances of the package before in each of six generic packages, whose
-- values wait for a generic of the design entity: past 65,536 of them, only
-- the declarations of the outermost are elaborated, and a warning says so (LRM
-- 14.4.2.9).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic g : natural = 1
-- CHECK-NEXT:   constant r : natural = 1
-- CHECK-NEXT:   constant s : ?
-- CHECK-NEXT: t.vhd:3065..3072: warning[DT0408]: evaluation stopped: this package instance waits for values of the hierarchy and holds more than 65536 instances, so those have static values only
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g0 is
  generic (z : natural);
  constant c : natural := z;
end package;
package g1 is
  generic (z : natural);
  package i0 is new work.g0 generic map (z => z);
  package i1 is new work.g0 generic map (z => z);
  package i2 is new work.g0 generic map (z => z);
  package i3 is new work.g0 generic map (z => z);
  package i4 is new work.g0 generic map (z => z);
  package i5 is new work.g0 generic map (z => z);
  package i6 is new work.g0 generic map (z => z);
  package i7 is new work.g0 generic map (z => z);
  constant c : natural := z;
end package;
package g2 is
  generic (z : natural);
  package i0 is new work.g1 generic map (z => z);
  package i1 is new work.g1 generic map (z => z);
  package i2 is new work.g1 generic map (z => z);
  package i3 is new work.g1 generic map (z => z);
  package i4 is new work.g1 generic map (z => z);
  package i5 is new work.g1 generic map (z => z);
  package i6 is new work.g1 generic map (z => z);
  package i7 is new work.g1 generic map (z => z);
  constant c : natural := z;
end package;
package g3 is
  generic (z : natural);
  package i0 is new work.g2 generic map (z => z);
  package i1 is new work.g2 generic map (z => z);
  package i2 is new work.g2 generic map (z => z);
  package i3 is new work.g2 generic map (z => z);
  package i4 is new work.g2 generic map (z => z);
  package i5 is new work.g2 generic map (z => z);
  package i6 is new work.g2 generic map (z => z);
  package i7 is new work.g2 generic map (z => z);
  constant c : natural := z;
end package;
package g4 is
  generic (z : natural);
  package i0 is new work.g3 generic map (z => z);
  package i1 is new work.g3 generic map (z => z);
  package i2 is new work.g3 generic map (z => z);
  package i3 is new work.g3 generic map (z => z);
  package i4 is new work.g3 generic map (z => z);
  package i5 is new work.g3 generic map (z => z);
  package i6 is new work.g3 generic map (z => z);
  package i7 is new work.g3 generic map (z => z);
  constant c : natural := z;
end package;
package g5 is
  generic (z : natural);
  package i0 is new work.g4 generic map (z => z);
  package i1 is new work.g4 generic map (z => z);
  package i2 is new work.g4 generic map (z => z);
  package i3 is new work.g4 generic map (z => z);
  package i4 is new work.g4 generic map (z => z);
  package i5 is new work.g4 generic map (z => z);
  package i6 is new work.g4 generic map (z => z);
  package i7 is new work.g4 generic map (z => z);
  constant c : natural := z;
end package;
package g6 is
  generic (z : natural);
  package i0 is new work.g5 generic map (z => z);
  package i1 is new work.g5 generic map (z => z);
  package i2 is new work.g5 generic map (z => z);
  package i3 is new work.g5 generic map (z => z);
  package i4 is new work.g5 generic map (z => z);
  package i5 is new work.g5 generic map (z => z);
  package i6 is new work.g5 generic map (z => z);
  package i7 is new work.g5 generic map (z => z);
  constant c : natural := z;
end package;
entity top is generic (g : natural := 1); end entity;
architecture a of top is
  package i is new work.g6 generic map (z => g);
  constant r : natural := i.c;
  constant s : natural := i.i7.c;
begin
end architecture;
