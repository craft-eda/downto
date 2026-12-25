-- A generic type whose actual is constrained, or a constraint that reads a
-- generic, gives a port of the root the range an actual would give it (DS-4,
-- LRM 5.3.2.2, 6.5.6.2): the port has no unknown.
-- RUN: downto design --top work.top -g image=11001 t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK:   generic image : type {{[0-9]+}} = "11001" (0 to 4) at
-- CHECK-NEXT:   port d : in type [[D:[0-9]+]], unresolved at
-- CHECK-NOT: unknown
-- FILE: t.vhd
entity top is
  generic (
    image : bit_vector := "101");
  port (
    d : in bit_vector(image'range));
end entity;
architecture rtl of top is
begin
end architecture;
