-- The generic package g declares only a function, so nothing in the instance q
-- waits but its generic, a constant of the subprogram that declares q (LRM 14.6):
-- q is elaborated all the same, and c = 4 + 1 + 100 = 105.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   generic n : natural = 4
-- CHECK-NEXT:   constant c : natural = 105
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural);
  function get return natural;
end package;
package body g is
  function get return natural is begin return w + 100; end function;
end package body;
entity top is
  generic (n : natural := 4);
end entity;
architecture t of top is
  function f return natural is
    constant e : natural := n + 1;
    package q is new work.g generic map (w => e);
  begin
    return q.get;
  end function;
  constant c : natural := f;
begin
end architecture;
