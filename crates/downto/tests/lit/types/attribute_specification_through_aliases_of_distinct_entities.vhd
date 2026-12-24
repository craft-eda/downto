-- Attribute specifications through aliases decorate what the aliases denote
-- (LRM 6.6.1, 7.2): two attributes of one type, one attribute of a type and
-- of a subtype of it, of two overloaded subprograms and of two literals are
-- each associated once. An overloaded designator that denotes one function
-- both by its name and by an alias of that name decorates it once.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  attribute att : integer;
  attribute other : integer;
  type t is (a, b);
  alias al is t;
  subtype s is t range a to a;
  alias sa is s;
  attribute att of t : type is 1;
  attribute other of al : type is 2;
  attribute att of sa : subtype is 3;
  function f return integer;
  function f return bit;
  alias f1 is f [return integer];
  alias f2 is f [return bit];
  attribute att of f1 : function is 1;
  attribute att of f2 : function is 2;
  alias aa is a [return t];
  alias ab is b [return t];
  attribute att of aa : literal is 1;
  attribute att of ab : literal is 2;
  function g return integer;
  alias g is g [return integer];
  attribute att of g : function is 1;
end package;
