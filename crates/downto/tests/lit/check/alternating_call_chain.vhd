package p is
  type T is range 0 to 7;
  function f(x : integer) return T;
  function g(x : T) return integer;
  constant a : integer := g(f(g(f(1))));
  constant b : integer := g(f(g(f(g(1)))));
end;
-- RUN: downto check %s | FileCheck %s
-- CHECK: 137..150 Call : integer
-- CHECK-NEXT: 178..194 Call : integer
