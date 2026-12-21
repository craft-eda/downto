-- Bounds that fit one type, a range under a type mark and universal
-- bounds give an index range its type (LRM 5.3.2.2).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  type my_int is range 0 to 10;
  function f return integer is begin return 2; end;
  function f return my_int is begin return 2; end;
  function g return integer is begin return 3; end;
  type t is array (1 to g) of bit;
  type u is array (my_int range 1 to f) of bit;
  type v is array (1 to 4) of bit;
begin
end;
