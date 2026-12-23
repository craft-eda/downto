-- A package declared in a library package reads a constant whose value
-- an external name gives: the nested package is elaborated where it is
-- declared, with the library package (LRM 14.4.2.1), so its constant
-- has a value for the reader.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r2 : integer = 104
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
  constant a : integer := << constant .top.u.c : integer >>;
  package inner is
    constant ia : integer := a + 100;
  end package;
end package;
entity reader is
end entity;
architecture a of reader is
  constant r2 : integer := work.p.inner.ia;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
