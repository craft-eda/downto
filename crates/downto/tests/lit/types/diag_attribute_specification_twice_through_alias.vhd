-- An alias denotes the named entity its name denotes, through any number of
-- aliases (LRM 6.6.1), so an attribute specification through it is the one
-- the entity can have for the attribute, whichever comes first (LRM 7.2):
-- for a type, a subtype, a subprogram, a literal, a component and a
-- predefined operation.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:141..144: error[DT0331]: type al already has a value of attribute att
-- CHECK: t.vhd:176..179: error[DT0331]: type am already has a value of attribute att
-- CHECK: t.vhd:347..350: error[DT0331]: type r already has a value of attribute att
-- CHECK: t.vhd:472..475: error[DT0331]: subtype sa already has a value of attribute att
-- CHECK: t.vhd:573..576: error[DT0331]: function fa already has a value of attribute att
-- CHECK: t.vhd:680..683: error[DT0331]: literal la already has a value of attribute att
-- CHECK: t.vhd:808..811: error[DT0331]: component ca already has a value of attribute att
-- CHECK: t.vhd:972..975: error[DT0331]: predefined operation eq2 already has a value of attribute att
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  attribute att : integer;
  type t is (a, b);
  alias al is t;
  alias am is al;
  attribute att of t : type is 1;
  attribute att of al : type is 2;
  attribute att of am : type is 3;
  type r;
  type ptr is access r;
  type r is record
    x : integer;
  end record;
  alias ar is r;
  attribute att of ar : type is 1;
  attribute att of r : type is 2;
  subtype s is integer range 0 to 3;
  alias sa is s;
  attribute att of s : subtype is 1;
  attribute att of sa : subtype is 1;
  function f return integer;
  alias fa is f [return integer];
  attribute att of f, fa : function is 1;
  alias la is a [return t];
  attribute att of a : literal is 1;
  attribute att of la : literal is 1;
  component c is
  end component;
  alias ca is c;
  attribute att of c : component is 1;
  attribute att of ca : component is 1;
  alias eq1 is "=" [t, t return boolean];
  alias eq2 is "=" [t, t return boolean];
  attribute att of eq1 : function is 1;
  attribute att of eq2 : function is 1;
end package;
