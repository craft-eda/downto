-- The full declaration of a deferred constant in a package body reads an
-- object elaborated after the first block that uses the package, which is
-- where the package and its body are elaborated (LRM 14.2): DT0465 at the
-- name, and the constant has no value.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r : ?
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT: t.vhd:230..263: error[DT0465]: c at :top:u:c is not yet elaborated where the external name is read during elaboration: the package is elaborated at the start of :top:v, which uses it (LRM 14.2) (in package @work.p)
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
end package;
package body p is
  constant k : integer := << constant .top.u.c : integer >>;
end package body;
use work.p.all;
entity reader is
end entity;
architecture a of reader is
  constant r : integer := k;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  v : entity work.reader;
  u : entity work.cell generic map (g => 4);
end architecture;
