-- A constant of a library package that reads an external name has the
-- value of its object wherever the hierarchy reads it: the package is
-- elaborated at the start of the first block that uses it, after the
-- object (LRM 14.2), and so is a package that reads it in turn, after it.
-- The value reaches a generic default, a constant, a subtype bound, a
-- signal and the range of a for generate statement.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     generic d : integer = 8
-- CHECK-NEXT:     constant r : integer = 4
-- CHECK-NEXT:     constant r2 : integer = 5
-- CHECK-NEXT:     constant r3 : integer = 4
-- CHECK-NEXT:     signal s : bit_vector(3 downto 0)
-- CHECK-NEXT:     g(1): for generate
-- CHECK-NEXT:       constant i : integer = 1
-- CHECK-NEXT:     g(2): for generate
-- CHECK-NEXT:       constant i : integer = 2
-- CHECK-NEXT:     g(3): for generate
-- CHECK-NEXT:       constant i : integer = 3
-- CHECK-NEXT:     g(4): for generate
-- CHECK-NEXT:       constant i : integer = 4
-- CHECK-NEXT:     g(5): for generate
-- CHECK-NEXT:       constant i : integer = 5
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
package pa is
  constant ka : integer := << constant .top.u.c : integer >>;
  subtype sa is integer range 0 to ka;
end package;
package pb is
  constant kb : integer := work.pa.ka + 1;
end package;
entity reader is
  generic (d : integer := work.pa.ka * 2);
end entity;
architecture a of reader is
  constant r : integer := work.pa.ka;
  constant r2 : integer := work.pb.kb;
  constant r3 : integer := work.pa.sa'high;
  signal s : bit_vector(work.pa.ka - 1 downto 0);
begin
  g : for i in 1 to work.pb.kb generate
  end generate;
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
