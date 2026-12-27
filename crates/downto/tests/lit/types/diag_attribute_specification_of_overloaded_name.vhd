-- A function has one value of an attribute, whatever another subprogram of its
-- name has, and a signature names one of the specified class (LRM 7.2).
-- attribute_specification_of_overloaded_name.vhd is the twin.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.top(rtl) architecture t.vhd
-- CHECK: error[DT0331]: function f already has a value of attribute n
-- CHECK-NEXT: error[DT0331]: no subprogram or enumeration literal f of this declarative part matches the signature
-- CHECK-NOT: error
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  attribute n : integer;
  attribute m : integer;
  function f (a : bit) return bit is
  begin
    return a;
  end function;
  procedure f (a : bit) is
  begin
  end procedure;
  attribute n of f : procedure is 1;
  attribute n of f : function is 2;
  attribute n of f [bit return bit] : function is 3;
  attribute m of f [bit] : function is 4;
begin
end architecture;
