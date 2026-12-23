-- A package body is elaborated with its package (LRM 14.2), so the names
-- in it are bound: the full declaration of a deferred constant reads an
-- external name, and the deferred constant has the value of that full
-- declaration where the hierarchy reads it (LRM 4.8), also through a
-- constant of the body that a function returns.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r : integer = 4
-- CHECK-NEXT:     constant rf : integer = 14
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
package p is
  constant k : integer;
  function f return integer;
end package;
package body p is
  constant k : integer := << constant .top.u.c : integer >>;
  constant kk : integer := k + 10;
  function f return integer is
  begin
    return kk;
  end function;
end package body;
use work.p.all;
entity reader is
end entity;
architecture a of reader is
  constant r : integer := k;
  constant rf : integer := f;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
