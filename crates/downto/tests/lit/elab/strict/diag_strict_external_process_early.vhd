-- Under --strict, a process whose declarative part reads, through an
-- external name or an alias of one, an object elaborated after the process
-- is DT0911: the declarative part of a process is elaborated with it, in
-- the order of the statements (LRM 14.2, 14.5.5). Constants and variables
-- alike are reported, each where the name is read.
-- RUN: not downto elab --strict --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   external constant .top.u.c : integer -> :top:u:c
-- CHECK-NEXT:   external constant .top.u.c : integer -> :top:u:c
-- CHECK-NEXT:   external constant .top.u.c : integer -> :top:u:c
-- CHECK-NEXT:   external constant .top.u.c : integer -> :top:u:c
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   p: process
-- CHECK-NEXT:     constant pc : integer = 4
-- CHECK-NEXT:     variable pv : integer
-- CHECK-NEXT:     variable pa : integer
-- CHECK-NEXT:   q: process
-- CHECK-NEXT:     constant qc : integer = 4
-- CHECK-NEXT: t.vhd:235..268: error[DT0911]: c at :top:u:c is not yet elaborated where the external name is read in the declarative part of a process: it is elaborated after this place (LRM 14.2, 14.5.5) (in instance :top)
-- CHECK-NEXT: t.vhd:299..332: error[DT0911]: c at :top:u:c is not yet elaborated where the external name is read in the declarative part of a process: it is elaborated after this place (LRM 14.2, 14.5.5) (in instance :top)
-- CHECK-NEXT: t.vhd:363..365: error[DT0911]: c at :top:u:c is not yet elaborated where alias ac of the external name is read in the declarative part of a process: it is elaborated after this place (LRM 14.2, 14.5.5) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is end; architecture a of leaf is constant c : integer := 4; begin end;
entity top is end entity;
architecture rtl of top is
  alias ac is << constant .top.u.c : integer >>;
begin
  p : process
    constant pc : integer := << constant .top.u.c : integer >>;
    variable pv : integer := << constant .top.u.c : integer >>;
    variable pa : integer := ac;
  begin wait; end process;
  u : entity work.leaf;
  q : process
    constant qc : integer := << constant .top.u.c : integer >>;
  begin wait; end process;
end architecture;
