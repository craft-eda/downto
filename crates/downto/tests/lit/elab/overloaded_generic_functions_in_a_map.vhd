-- Two generic functions of one designator and of different profiles are no
-- homographs (LRM 12.3). The one that a formal names is the one that the
-- profile of the actual conforms to (LRM 6.5.7.2, 12.5): u with one parameter,
-- b with two, whatever order the generics and the associations are in.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NOT: error
-- CHECK:   constant x1 : integer = 20105
-- CHECK-NEXT:   constant x2 : integer = 20105
-- CHECK-NEXT:   constant x3 : integer = 20105
-- CHECK-NEXT:   constant y1 : integer = 20105
-- CHECK-NEXT:   constant y2 : integer = 20105
-- CHECK-NEXT:   constant z1 : integer = 20105
-- CHECK-NEXT:   constant i1 : integer = 20105
-- CHECK-NEXT:   constant f1 : integer = 20105
-- CHECK-NOT: error
-- FILE: t.vhd
package fs is
  function b(l, r : integer) return integer;
  function u(l : integer) return integer;
end package;
package body fs is
  function b(l, r : integer) return integer is begin return l * r; end;
  function u(l : integer) return integer is begin return 100 + l; end;
end package body;
package ub is
  generic (function "-"(l : integer) return integer;
           function "-"(l, r : integer) return integer);
  function f(l, r : integer) return integer;
end package;
package body ub is
  function f(l, r : integer) return integer is
  begin
    return 1000 * (l - r) + (-r);
  end function;
end package body;
package bu is
  generic (function "-"(l, r : integer) return integer;
           function "-"(l : integer) return integer);
  function f(l, r : integer) return integer;
end package;
package body bu is
  function f(l, r : integer) return integer is
  begin
    return 1000 * (l - r) + (-r);
  end function;
end package body;
-- The unary one is associated, and the binary one has its default.
package bd is
  generic (function "-"(l, r : integer) return integer is <>;
           function "-"(l : integer) return integer is <>);
  function f(l, r : integer) return integer;
end package;
package body bd is
  function f(l, r : integer) return integer is
  begin
    return 1000 * (l - r) + (-r);
  end function;
end package body;
package id is
  generic (function g(l, r : integer) return integer;
           function g(l : integer) return integer);
  function f(l, r : integer) return integer;
end package;
package body id is
  function f(l, r : integer) return integer is
  begin
    return 1000 * g(l, r) + g(r);
  end function;
end package body;
entity top is end entity;
architecture rtl of top is
  package p1 is new work.ub generic map ("-" => work.fs.u, "-" => work.fs.b);
  package p2 is new work.ub generic map ("-" => work.fs.b, "-" => work.fs.u);
  package p3 is new work.ub generic map (work.fs.u, work.fs.b);
  package q1 is new work.bu generic map ("-" => work.fs.u, "-" => work.fs.b);
  package q2 is new work.bu generic map ("-" => work.fs.b, "-" => work.fs.u);
  package r1 is new work.bd generic map ("-" => work.fs.u);
  package s1 is new work.id generic map (g => work.fs.u, g => work.fs.b);
  function h
    generic (function "-"(l, r : integer) return integer;
             function "-"(l : integer) return integer)
    parameter (l, r : integer) return integer is
  begin
    return 1000 * (l - r) + (-r);
  end function;
  function h1 is new h generic map ("-" => work.fs.u, "-" => work.fs.b);
  constant x1 : integer := p1.f(4, 5);
  constant x2 : integer := p2.f(4, 5);
  constant x3 : integer := p3.f(4, 5);
  constant y1 : integer := q1.f(4, 5);
  constant y2 : integer := q2.f(4, 5);
  constant z1 : integer := r1.f(25, 5);
  constant i1 : integer := s1.f(4, 5);
  constant f1 : integer := h1(4, 5);
begin
end architecture;
