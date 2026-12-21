-- A discrete range whose bounds fit two types and that nothing else types
-- is ambiguous (LRM 5.3.2.2): f returns integer and my_int.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:194..200: error[DT0305]: the bounds of this range fit more than one type (integer, my_int): a discrete range must have one (LRM 5.3.2.2)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  type my_int is range 0 to 10;
  function f return integer is begin return 2; end;
  function f return my_int is begin return 2; end;
  type t is array (1 to f) of bit;
begin
end;
