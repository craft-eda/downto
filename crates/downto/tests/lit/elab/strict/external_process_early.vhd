-- By default a process whose declarative part reads an object elaborated
-- after it, through an external name or an alias of one, is accepted
-- (DT0911 of the strict mode table; LRM 14.2, 14.5.5).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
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
