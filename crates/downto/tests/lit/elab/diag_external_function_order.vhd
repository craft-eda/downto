-- A function of a library package called while the hierarchy is elaborated
-- reads the external names of its body then (LRM 14.2): called by a
-- constant before the instance whose generic it names, the read is
-- reported at the name in the package body; called by a constant of a
-- block after the instance, the constant has the value.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant early : ?
-- CHECK-NEXT:   external constant .top.u.g : integer -> :top:u:g
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:     generic g : integer = 3
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     constant late : integer = 3
-- CHECK-NEXT:     external constant .top.u.g : integer -> :top:u:g
-- CHECK-NEXT: t.vhd:133..166: error[DT0465]: g at :top:u:g is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package fk is
  function width return integer;
end package;
package body fk is
  function width return integer is
  begin
    return << constant .top.u.g : integer >>;
  end function;
end package body;
entity leaf is generic (g : integer := 3); end entity;
architecture a of leaf is begin end architecture;
use work.fk.all;
entity top is end entity;
architecture rtl of top is
  constant early : integer := width;
begin
  u : entity work.leaf;
  b : block
    constant late : integer := width;
  begin
  end block;
end architecture;
