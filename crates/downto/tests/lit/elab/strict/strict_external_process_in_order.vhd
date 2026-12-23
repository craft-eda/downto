-- Under --strict a process whose declarative part reads, through an
-- external name or an alias of one, an object elaborated before it is
-- accepted, as is a name its statements read (LRM 14.2, 14.5.5).
-- RUN: downto elab --strict --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   external constant .top.u.c : integer -> :top:u:c
-- CHECK-NEXT:   external constant .top.u.c : integer -> :top:u:c
-- CHECK-NEXT:   external constant .top.u.c : integer -> :top:u:c
-- CHECK-NEXT:   external constant .top.u.c : integer -> :top:u:c
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   p: process
-- CHECK-NEXT:     variable pv : integer
-- CHECK-NEXT:   q: process
-- CHECK-NEXT:     constant qc : integer = 4
-- CHECK-NEXT:     variable qv : integer
-- CHECK-NEXT:     variable qa : integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is end; architecture a of leaf is constant c : integer := 4; begin end;
entity top is end entity;
architecture rtl of top is
  alias ac is << constant .top.u.c : integer >>;
begin
  p : process
    variable pv : integer;
  begin
    pv := << constant .top.u.c : integer >>;
    wait;
  end process;
  u : entity work.leaf;
  q : process
    constant qc : integer := << constant .top.u.c : integer >>;
    variable qv : integer := << constant .top.u.c : integer >>;
    variable qa : integer := ac;
  begin wait; end process;
end architecture;
