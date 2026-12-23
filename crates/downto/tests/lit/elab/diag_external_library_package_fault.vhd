-- A constant of a library package whose value, read through an external
-- name, is outside its subtype: DT0400 in the package, and the constant has
-- no value where the hierarchy reads it.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r : ?
-- CHECK-NEXT: t.vhd:173..211: error[DT0400]: value -6 is outside the range 0 to 2147483647 of natural (in package @work.pa)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is generic (g : integer := 1); end entity;
architecture a of cell is constant c : integer := g; begin end architecture;
package pa is
  constant ka : natural := << constant .top.u.c : integer >> - 10;
end package;
entity reader is end entity;
architecture a of reader is constant r : integer := work.pa.ka; begin end architecture;
entity top is end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
