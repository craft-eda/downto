-- The signature of a specification matches by base type (LRM 4.5.3), also of types and
-- subtypes seen through a package instance, and an alias in it denotes the subprogram
-- that is decorated (LRM 6.6.1, 7.2): these need no body (LRM 4.3, 16.3, 20.2.4).
-- rule_diag_foreign_subprogram_by_instances_and_aliases.vhd is the twin.
-- RUN: downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK-NOT: DT0600
-- FILE: t.vhd
package holder is
  generic (n : integer);
  type t is (x, y);
  subtype s is t;
  subtype twice is s;
  alias other is twice;
end package;
package generic_type is
  generic (type t);
  subtype s is t;
end package;
package nested is
  generic (n : integer);
  package inner is new work.holder generic map (n);
end package;
package i is new work.holder generic map (1);
package g is new work.generic_type generic map (t => bit);
package n is new work.nested generic map (1);
package through_interface is
  generic (package h is new work.holder generic map (<>));
  procedure p(v : in h.t);
  attribute foreign of p [h.other] : procedure is "lib p";
end package;
package header is
  generic (type t);
  generic map (t => bit);
  procedure p(v : in bit);
  attribute foreign of p [t] : procedure is "lib p";
end package;
library ieee;
use ieee.fixed_pkg.all;
entity e is
end entity;
architecture rtl of e is
  function f(v : u_sfixed) return integer;
  attribute foreign of f [sfixed return integer] : function is "lib f";
  procedure p(v : in work.i.t);
  attribute foreign of p [work.i.other] : procedure is "lib p";
  procedure q(v : in bit);
  attribute foreign of q [work.g.s] : procedure is "lib q";
  procedure r(v : in work.n.inner.s);
  attribute foreign of r [work.n.inner.twice] : procedure is "lib r";
  signal b : bit;
  subtype of_object is b'subtype;
  procedure o(v : in bit);
  attribute foreign of o [of_object] : procedure is "lib o";
begin
end architecture;
architecture by_alias of e is
  procedure p(x : in bit);
  alias q is p [bit];
  attribute foreign of q : procedure is "lib p";
  function f(x : in bit) return bit;
  function f(x : in integer) return bit;
  alias f_bit is f [bit return bit];
  alias again is f_bit [bit return bit];
  alias g is f [integer return bit];
  attribute foreign of again [bit return bit], g : function is "lib f";
  procedure r(x : in work.i.t);
  package pack is
    alias inner is r [work.i.s];
  end package;
  alias outer is pack.inner [work.i.other];
  attribute foreign of outer : procedure is "lib r";
  procedure v(x : in work.i.t);
  package generic_pack is
    generic (n : integer);
    subtype own is work.i.s;
    alias inner is v [own];
  end package;
  package instance is new generic_pack generic map (1);
  alias of_instance is instance.inner [work.i.other];
  attribute foreign of of_instance : procedure is "lib v";
begin
end architecture;
