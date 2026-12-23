-- Under --strict, a function called in the declarative part of a process
-- that reads, through an external name, an object elaborated after the
-- process is DT0911 at the name (LRM 14.2, 14.5.5), whether the function
-- is declared in the architecture or in a process; one called by a process
-- after the object is not.
-- RUN: not downto elab --strict --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   external constant .top.u.c : integer -> :top:u:c
-- CHECK-NEXT:   external constant .top.u.c : integer -> :top:u:c
-- CHECK-NEXT:   external constant .top.u.c : integer -> :top:u:c
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   p: process
-- CHECK-NEXT:     constant pc : integer = 4
-- CHECK-NEXT:   p2: process
-- CHECK-NEXT:     constant p2c : integer = 4
-- CHECK-NEXT:   q: process
-- CHECK-NEXT:     constant qc : integer = 4
-- CHECK-NEXT: t.vhd:181..214: error[DT0911]: c at :top:u:c is not yet elaborated where the external name is read in the declarative part of a process: it is elaborated after this place (LRM 14.2, 14.5.5) (in instance :top)
-- CHECK-NEXT: t.vhd:370..403: error[DT0911]: c at :top:u:c is not yet elaborated where the external name is read in the declarative part of a process: it is elaborated after this place (LRM 14.2, 14.5.5) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is end; architecture a of leaf is constant c : integer := 4; begin end;
entity top is end entity;
architecture rtl of top is
  function f return integer is begin return << constant .top.u.c : integer >>; end function;
begin
  p : process
    constant pc : integer := f;
  begin wait; end process;
  p2 : process
    function h return integer is begin return << constant .top.u.c : integer >>; end function;
    constant p2c : integer := h;
  begin wait; end process;
  u : entity work.leaf;
  q : process
    function g return integer is begin return << constant .top.u.c : integer >>; end function;
    constant qc : integer := g;
  begin wait; end process;
end architecture;
