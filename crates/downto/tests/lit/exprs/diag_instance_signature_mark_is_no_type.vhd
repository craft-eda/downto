-- A generic type of a subprogram that a homograph hides is not visible in the
-- signature of an instantiation (LRM 12.3 r, 12.4 a). A type mark there means
-- what is directly visible, which has to be a type or subtype (LRM 4.5.3).
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error[
-- CHECK: error[DT0218]: t denotes constant t, not a type or subtype
-- CHECK: error[DT0218]: t denotes function t, not a type or subtype
-- CHECK: error[DT0218]: t denotes constant t, not a type or subtype
-- CHECK-NOT: error[
-- FILE: t.vhd
package p is
  function f generic (type t) parameter (x : bit) return integer;
end package;
use work.p.all;
package object is
  constant t : integer := 1;
  function f (x : bit) return integer;
  function f generic (n : integer) parameter (x : integer) return integer;
  function g is new f [t return integer] generic map (3);
end package;
use work.p.all;
package overloaded is
  function t return integer;
  function t return bit;
  function f (x : bit) return integer;
  function f generic (n : integer) parameter (x : integer) return integer;
  function g is new f [t return integer] generic map (3);
end package;
package nested is
  constant t : integer := 1;
  function f generic (type t) parameter (x : bit) return integer;
  package inner is
    function f (x : bit) return integer;
    function f generic (n : integer) parameter (x : integer) return integer;
    function g is new f [t return integer] generic map (3);
  end package;
end package;
-- Another subprogram of the name has a generic type t, which hides the
-- constant (LRM 12.3).
use work.p.all;
package other is
  constant t : integer := 1;
  function f (x : bit) return integer;
  function f generic (type t) parameter (x : t) return integer;
  function g is new f [t return integer] generic map (bit);
end package;
