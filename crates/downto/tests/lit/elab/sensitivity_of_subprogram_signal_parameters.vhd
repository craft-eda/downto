-- The set a process sensitive to all signals waits on takes in the signals
-- its subprograms read, without their formal signal parameters and members
-- of those (LRM 11.3): f and g are left out, and i in the index expression
-- of the indexed name f(i) is not. The selected name g(k).v adds its longest
-- static prefix alone (10.2), which is g, so k is not in the set.
-- RUN: downto elab --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK:     sensitivity all: s, c, i, t(0)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is end entity;
architecture a of e is
  type cell is record
    v : bit;
  end record;
  type cells is array (0 to 1) of cell;
  signal s, t : bit_vector(0 to 1);
  signal c : cells;
  signal i, k : integer range 0 to 1;
  signal y : bit;
begin
  process (all)
    procedure p(signal f : in bit_vector; signal g : in cells) is
      variable b : bit;
    begin
      b := f(i);
      b := g(k).v;
      b := t(0);
    end procedure;
  begin
    p(s, c);
    y <= '1';
  end process;
end architecture;
