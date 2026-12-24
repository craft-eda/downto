-- A process sensitive to all signals it reads is sensitive to those in
-- the index expressions of its targets, whichever prefix of the target
-- they index (LRM 11.3).
-- RUN: downto elab --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK:     sensitivity all: i, j, k, d
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is end entity;
architecture a of e is
  type cell is record
    v : bit_vector(0 to 1);
  end record;
  type row is array (0 to 1) of cell;
  type grid is array (0 to 1) of row;
  signal i, j, k : integer range 0 to 1;
  signal d : bit;
begin
  process (all)
    variable x : grid;
  begin
    x(i)(j).v(k) := d;
  end process;
end architecture;
