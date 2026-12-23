-- By default a function called in the declarative part of a process that
-- reads an object elaborated after the process through an external name is
-- accepted, and the constant has the value (DT0911 of the strict mode table;
-- LRM 14.2, 14.5.5).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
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
