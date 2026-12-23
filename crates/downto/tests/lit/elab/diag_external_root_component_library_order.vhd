-- A component declaration of the root architecture has a generic default
-- that reads a library package, so the root block references the package,
-- which is elaborated at the start of the root, before the instance whose
-- object its constant reads (LRM 14.2): DT0465 at the external name.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.mid(a)
-- CHECK-NEXT:     generic w : ?
-- CHECK-NEXT:     signal s : ?
-- CHECK-NEXT:     statements: not elaborated, a generic has no value
-- CHECK-NEXT:   x: not elaborated, a local generic has no value
-- CHECK-NEXT: t.vhd:177..210: error[DT0465]: c at :top:u:c is not yet elaborated where the external name is read during elaboration: the package is elaborated at the start of :top, which uses it (LRM 14.2) (in package @work.pa)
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
end package;
entity mid is
  generic (w : integer := work.pa.ka * 2);
end entity;
architecture a of mid is
  signal s : bit_vector(w - 1 downto 0);
begin
  gg : for i in 1 to work.pa.ka generate
  begin
  end generate;
end architecture;
entity top is
end entity;
architecture rtl of top is
  component mid is
    generic (w : integer := work.pa.ka * 3);
  end component;
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.mid;
  x : component mid;
end architecture;
