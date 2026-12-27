-- A name in an entity name list stands for the entities of the specified class
-- alone (LRM 7.2): a function and a procedure of one name each have a value of
-- the attribute from a specification of their class, and so has a literal of that
-- name. The body of a subprogram declared before is no entity of its own, so a
-- signature after it matches one.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.top(rtl) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  attribute n : integer;
  attribute m : integer;
  type t is (f, g);
  function f (a : bit) return bit;
  function f (a : bit) return bit is
  begin
    return a;
  end function;
  procedure f (a : bit) is
  begin
  end procedure;
  attribute n of f : function is 1;
  attribute n of f : procedure is 2;
  attribute n of f : literal is 3;
  attribute m of f [bit return bit] : function is 4;
begin
end architecture;
