-- In the signature of a subprogram instantiation the formal generic types of
-- the uninstantiated subprograms that its name denotes are visible by
-- selection, and hide other declarations of their names (LRM 4.4, 4.5.3,
-- 12.3 r). So an ordinary or generic-mapped homograph with an outer type of
-- the name is not meant, two uninstantiated subprograms are told apart by
-- their generic types, and no outer type is needed. A generic type that no
-- subprogram of the name has means what it does elsewhere, as after an alias.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK-NOT: error
-- CHECK: work.aliased package
-- CHECK: g(a) : std.standard.integer via work.aliased.g
-- CHECK: m('1') : std.standard.integer via work.aliased.m
-- CHECK: work.mapped package
-- CHECK: g(true) : std.standard.integer via work.mapped.g
-- CHECK: work.no_outer package
-- CHECK: g('1') : std.standard.integer via work.no_outer.g
-- CHECK: work.outer_t package
-- CHECK: g('1') : std.standard.integer via work.outer_t.g
-- CHECK: f(a) : std.standard.integer via work.outer_t.f
-- CHECK: work.results package
-- CHECK: g(1) : std.standard.bit via work.results.g
-- CHECK: work.several package
-- CHECK: g('1', true) : std.standard.integer via work.several.g
-- CHECK: h(true, '1') : std.standard.integer via work.several.h
-- CHECK: work.told_apart package
-- CHECK: g('1') : std.standard.integer via work.told_apart.g
-- CHECK: h('1') : std.standard.integer via work.told_apart.h
-- CHECK: work.used package
-- CHECK: g('1') : std.standard.integer via work.used.g
-- CHECK-NOT: error
-- FILE: t.vhd
package outer_types is
  type t is (a, b);
end package;
use work.outer_types.all;
package used is
  function f generic (type t) parameter (x : t) return integer;
  function f (x : t) return integer;
  function g is new f [t return integer] generic map (bit);
  constant c : integer := g('1');
end package;
package outer_t is
  type t is (a, b);
  function f generic (type t) parameter (x : t) return integer;
  function f (x : t) return integer;
  function g is new f [t return integer] generic map (bit);
  constant c : integer := g('1');
  constant d : integer := f(a);
end package;
package no_outer is
  function f generic (type t) parameter (x : t) return integer;
  function f (x : character) return integer;
  function g is new f [t return integer] generic map (bit);
  constant c : integer := g('1');
end package;
package mapped is
  type t is (a, b);
  function f generic (type t) parameter (x : t) return integer;
  function f generic (type t) generic map (t => bit) parameter (x : t) return integer;
  function g is new f [t return integer] generic map (boolean);
  constant c : integer := g(true);
end package;
package several is
  type t is (a, b);
  type u is (c, d);
  function f generic (type t; type u; type v) parameter (x : t; y : u) return v;
  function f (x : t; y : u) return integer;
  function f generic (type t; type u; type v) parameter (x : u; y : t) return v;
  function g is new f [t, u return v] generic map (bit, boolean, integer);
  function h is new f [u, t return v] generic map (bit, boolean, integer);
  constant k : integer := g('1', true) + h(true, '1');
end package;
package results is
  type t is (a, b);
  function f generic (type t) parameter (x : integer) return t;
  function f (x : integer) return t;
  function g is new f [integer return t] generic map (bit);
  constant k : bit := g(1);
end package;
package told_apart is
  function f generic (type s) parameter (x : s) return integer;
  function f generic (type t; n : integer) parameter (x : t) return integer;
  function g is new f [s return integer] generic map (bit);
  function h is new f [t return integer] generic map (bit, 1);
  constant k : integer := g('1') + h('1');
end package;
package procedures is
  type t is (a, b);
  procedure p generic (type t) parameter (x : t);
  procedure p (x : t);
  procedure q is new p [t] generic map (bit);
end package;
package aliased is
  type t is (a, b);
  function f generic (type t; n : integer) parameter (x : integer) return t;
  function f generic (type t) parameter (x : t) return integer;
  function h generic (n : integer) parameter (x : t) return integer;
  function h (x : bit) return integer;
  alias al is h [t return integer];
  function al (x : bit) return integer;
  function g is new al [t return integer] generic map (1);
  function m is new work.no_outer.f [t return integer] generic map (bit);
  constant k : integer := g(a) + m('1');
end package;
