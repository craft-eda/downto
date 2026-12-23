-- An attribute whose prefix is an external name reads the object the name
-- denotes: before the instance that declares it the read is reported
-- (LRM 14.2), after it the attribute has its value.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant w0 : ?
-- CHECK-NEXT:   external signal .top.core : ? -> ?
-- CHECK-NEXT:   core: work.core(a)
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     constant w1 : ?
-- CHECK-NEXT:     external signal .top.core : ? -> ?
-- CHECK-NEXT: t.vhd:21..24: error[DT0101]: a reserved word cannot be an identifier
-- CHECK-NEXT: t.vhd:196..216: warning[DT0467]: the external name is of class signal, but core at :top:core is not an object (LRM 8.7); the name is evaluated only during simulation (in instance :top)
-- CHECK-NEXT: t.vhd:216..216: error[DT0101]: expected a pathname element
-- CHECK-NEXT: t.vhd:318..338: warning[DT0467]: the external name is of class signal, but core at :top:core is not an object (LRM 8.7); the name is evaluated only during simulation (in instance :top)
-- CHECK-NEXT: t.vhd:338..338: error[DT0101]: expected a pathname element
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity core is port (bus : in bit_vector(7 downto 0) := (others => '0')); end; architecture a of core is begin end;
entity top is end entity;
architecture rtl of top is
  constant w0 : integer := << signal .top.core.bus : bit_vector >>'length;
begin
  core : entity work.core;
  b : block
    constant w1 : integer := << signal .top.core.bus : bit_vector >>'length;
  begin end block;
end architecture;
