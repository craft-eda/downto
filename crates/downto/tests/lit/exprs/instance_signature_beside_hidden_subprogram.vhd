-- The name in a subprogram instantiation does not denote a subprogram that a
-- homograph hides, one of an enclosing region (LRM 12.3) or one that a use
-- clause would make visible (12.4 a). So the generic types of that subprogram
-- are not visible in the signature, and a type mark means what is directly
-- visible, or the generic type of a subprogram that is not hidden (12.3 r).
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: g('1') : std.standard.integer via work.both.g
-- CHECK: g(a) : std.standard.integer via work.nested.inner.g
-- CHECK: g(a) : std.standard.integer via work.u.g
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  function f generic (type t) parameter (x : bit) return integer;
  function k generic (type s) parameter (x : bit) return integer;
end package;
use work.p.all;
package u is
  type t is (a, b);
  function f (x : bit) return integer;
  function f generic (n : integer) parameter (x : t) return integer;
  function g is new f [t return integer] generic map (3);
  constant c : integer := g(a);
end package;
package nested is
  type t is (a, b);
  function f generic (type t) parameter (x : bit) return integer;
  package inner is
    function f (x : bit) return integer;
    function f generic (n : integer) parameter (x : t) return integer;
    function g is new f [t return integer] generic map (3);
    constant c : integer := g(a);
  end package;
end package;
use work.p.all;
package both is
  type t is (a, b);
  function f generic (type t) parameter (x : t) return integer;
  function f (x : t) return integer;
  function f (x : bit) return integer;
  function g is new f [t return integer] generic map (bit);
  constant c : integer := g('1');
end package;
