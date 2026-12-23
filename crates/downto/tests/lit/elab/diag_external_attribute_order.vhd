-- An attribute whose prefix is an external name reads the object the name
-- denotes: before the instance that declares it the read is reported
-- (LRM 14.2), after it the attribute has its value.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant w0 : ?
-- CHECK-NEXT:   external signal .top.dut.data : bit_vector -> :top:dut:data
-- CHECK-NEXT:   dut: work.dut(a)
-- CHECK-NEXT:     port data : in bit_vector(7 downto 0)
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     constant w1 : integer = 8
-- CHECK-NEXT:     external signal .top.dut.data : bit_vector -> :top:dut:data
-- CHECK-NEXT: t.vhd:195..234: error[DT0465]: data at :top:dut:data is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity dut is port (data : in bit_vector(7 downto 0) := (others => '0')); end; architecture a of dut is begin end;
entity top is end entity;
architecture rtl of top is
  constant w0 : integer := << signal .top.dut.data : bit_vector >>'length;
begin
  dut : entity work.dut;
  b : block
    constant w1 : integer := << signal .top.dut.data : bit_vector >>'length;
  begin end block;
end architecture;
