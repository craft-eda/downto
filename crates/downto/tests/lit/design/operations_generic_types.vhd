-- In an instance of a package the operators = and /= of a generic type are
-- the predefined ones of its actual, also where the user has declared others,
-- while a generic function "+" is what the map gives: a predefined operation,
-- one of an IEEE package or a callee. An alias in the package follows its
-- instance (DS-11, LRM 4.9, 6.5.3, 6.5.4, 6.6.3, 14.3.3.1).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: t1 <= subprogram 0(p, q) : type {{[0-9]+}}
-- CHECK: t2 <= subprogram 1(p, q) : type {{[0-9]+}}
-- CHECK: t3 <= (p = q) : type {{[0-9]+}}
-- CHECK: t4 <= subprogram 2(u, v) : type {{[0-9]+}}
-- CHECK: p1 <= subprogram 4(p, q) : type {{[0-9]+}}
-- CHECK: i1 <= subprogram 5(i, j) : type {{[0-9]+}}
-- CHECK: u1 <= subprogram 6(u, v) as type {{[0-9]+}}
-- CHECK: subprogram 0: function work.types."="[work.types.pair, work.types.pair return std.standard.boolean] return type {{[0-9]+}}
-- CHECK: return value (l.a = r.a) : type {{[0-9]+}}
-- CHECK: subprogram 1: function work.top(rtl).gp.same[work.gen.t, work.gen.t return std.standard.boolean] return type {{[0-9]+}} in block 0
-- CHECK: return value (l = r) : type {{[0-9]+}}
-- CHECK: subprogram 2: function work.top(rtl).gu.same[work.gen.t, work.gen.t return std.standard.boolean] return type {{[0-9]+}} in block 0
-- CHECK: return value (l = r) : type {{[0-9]+}}
-- CHECK: subprogram 3: function work.types."+"[work.types.pair, work.types.pair return work.types.pair] return type {{[0-9]+}}
-- CHECK: return value l
-- CHECK: subprogram 4: function work.top(rtl).gp.sum[work.gen.t, work.gen.t return work.gen.t] return type {{[0-9]+}} in block 0
-- CHECK: return value subprogram 3(l, r) : type {{[0-9]+}}
-- CHECK: subprogram 5: function work.top(rtl).gi.sum[work.gen.t, work.gen.t return work.gen.t] return type {{[0-9]+}} in block 0
-- CHECK: return value (l + r) : type {{[0-9]+}}
-- CHECK: subprogram 6: function work.top(rtl).gu.sum[work.gen.t, work.gen.t return work.gen.t] return type {{[0-9]+}} in block 0
-- CHECK: return value ieee.numeric_std."+"[ieee.numeric_std.unresolved_unsigned, ieee.numeric_std.unresolved_unsigned return ieee.numeric_std.unresolved_unsigned](l, r) : type {{[0-9]+}}
-- FILE: t.vhd
package gen is
  generic (type t; function "+"(l, r : t) return t is <>);
  function same(l, r : t) return boolean;
  function sum(l, r : t) return t;
  alias eq is "="[t, t return boolean];
end package;
package body gen is
  function same(l, r : t) return boolean is
  begin
    return l = r;
  end function;
  function sum(l, r : t) return t is
  begin
    return l + r;
  end function;
end package body;
package types is
  type pair is record
    a, b : integer;
  end record;
  function "="(l, r : pair) return boolean;
  function "+"(l, r : pair) return pair;
end package;
package body types is
  function "="(l, r : pair) return boolean is
  begin
    return l.a = r.a;
  end function;
  function "+"(l, r : pair) return pair is
  begin
    return l;
  end function;
end package body;
library ieee;
use ieee.numeric_std.all, work.types.all;
entity top is
  port (p, q : in pair; i, j : in integer; u, v : in unsigned(3 downto 0));
end entity;
architecture rtl of top is
  package gp is new work.gen generic map (t => pair);
  package gi is new work.gen generic map (t => integer);
  package gu is new work.gen generic map (t => unsigned);
  signal t1, t2, t3, t4 : boolean;
  signal p1 : pair;
  signal i1 : integer;
  signal u1 : unsigned(3 downto 0);
begin
  t1 <= p = q;
  t2 <= gp.same(p, q);
  t3 <= gp.eq(p, q);
  t4 <= gu.same(u, v);
  p1 <= gp.sum(p, q);
  i1 <= gi.sum(i, j);
  u1 <= gu.sum(u, v);
end architecture;
