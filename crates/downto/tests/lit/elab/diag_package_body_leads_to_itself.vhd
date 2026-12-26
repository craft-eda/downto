-- A package whose body holds, by way of another package, an instance of
-- itself has no equivalent of finite size (LRM 4.9): the instances in it have
-- no values, whether the package between is a generic one, as n, or declares
-- the instance itself, as o, which cannot be instantiated.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: constant a : ?
-- CHECK: constant b : ?
-- CHECK: constant c : integer = 7
-- CHECK-NOT: DT0408
-- CHECK: error[DT0354]: o is not an uninstantiated package
-- CHECK: warning[DT0470]: e is not known: ni is declared in an instance of m and leads to another one by way of ip, so the instances have no end (LRM 4.9)
-- CHECK-NOT: DT0408
-- FILE: t.vhd
package h is
  generic (k : integer);
  package m is
    generic (j : integer);
    constant d : integer := j;
    function f return integer;
    function g return integer;
  end package;
end package;
package h1 is new work.h generic map (k => 10);
package body h is
  package body m is
    package n is
      generic (z : integer);
      package ip is new work.h1.m generic map (j => z);
      constant e : integer := ip.d;
    end package;
    package ni is new n generic map (z => 3);
    package o is
      package ip is new work.h1.m generic map (j => 3);
      constant e : integer := ip.d;
    end package;
    package oi is new o;
    function f return integer is
    begin
      return ni.e;
    end function;
    function g return integer is
    begin
      return oi.e;
    end function;
  end package body;
end package body;
package m2 is new work.h1.m generic map (j => 7);
entity top is
end entity;
architecture x of top is
  constant a : integer := work.m2.f;
  constant b : integer := work.m2.g;
  constant c : integer := work.m2.d;
begin
end architecture;
