-- The call that is the prefix of a record element is chosen as any call is,
-- and is in the disputed family where any call is: it applies a declared
-- operator to numeric literals, or has an attribute value, and more than one
-- interpretation fits (LRM 9.3.6, 12.5). The whole complete context is then
-- deferred, whatever interpretation needs no conversion, and nothing in it is
-- reported. That holds for an operator in an aggregate too, whose
-- interpretations are known only when its elements are typed. A call outside
-- the family is typed.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK:   {{[0-9.]+}} g(1 < 2).s : deferred (disputed)
-- CHECK-NEXT:   {{[0-9.]+}} g(1 < 2) : deferred (disputed)
-- CHECK:   {{[0-9.]+}} n(v'length).s : deferred (disputed)
-- CHECK-NEXT:   {{[0-9.]+}} n(v'length) : deferred (disputed)
-- CHECK:   {{[0-9.]+}} h.t(1 < 2).s : deferred (disputed)
-- CHECK-NEXT:   {{[0-9.]+}} h.t(1 < 2) : deferred (disputed)
-- CHECK:   {{[0-9.]+}} g(true).s : std.standard.string element s
-- CHECK-NEXT:   {{[0-9.]+}} g(true) : work.p.r1 via work.p.g[1]
-- CHECK:   {{[0-9.]+}} q(vec'(1 + 2, 3)).s : deferred (disputed)
-- CHECK-NEXT:   {{[0-9.]+}} q(vec'(1 + 2, 3)) : deferred (disputed)
-- FILE: t.vhd
package p is
  type num is range 0 to 100;
  type r1 is record
    s : string(1 to 3);
  end record;
  type r2 is record
    s : string(1 to 3);
  end record;
  type t1 is array (boolean) of r1;
  type t2 is array (num range 0 to 1) of r2;
  type q1 is record
    t : t1;
  end record;
  type q2 is record
    t : t2;
  end record;
  type vec is array (0 to 1) of num;
  function "+"(l, r : integer) return num;
  function q(x : vec) return r1;
  function q(x : vec) return r2;
  function h return q1;
  function h return q2;
  function "<"(l, r : integer) return num;
  function g(b : boolean) return r1;
  function g(b : num) return r2;
  function n(x : integer) return r1;
  function n(x : num) return r2;
  constant v : bit_vector(0 to 3) := "0000";
  constant a : string := g(1 < 2).s;
  constant b : string := n(v'length).s;
  constant d : string := h.t(1 < 2).s;
  constant c : string := g(true).s;
  constant e : string := q(vec'(1 + 2, 3)).s;
end package;
