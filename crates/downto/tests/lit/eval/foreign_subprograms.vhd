-- What a foreign subprogram does is not known, so neither is the value of a call of
-- one, whatever its body says (LRM 4.3, 14.6): the call is one of a subprogram
-- without a body. It is one by the attribute FOREIGN of package STANDARD (16.3), for
-- the overload that a signature selects (4.5.3), in each instance of its package and
-- through an alias, a generic subprogram or another subprogram that calls it.
-- RESOLUTION_LIMIT of STD.ENV, which the tool implements itself, keeps its value.
-- RUN: downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.fp package t.vhd
-- CHECK-NEXT: work.fp package body t.vhd
-- CHECK-NEXT: work.gp package t.vhd
-- CHECK-NEXT: work.gp package body t.vhd
-- CHECK-NEXT: work.own package t.vhd
-- CHECK-NEXT: work.own package body t.vhd
-- CHECK-NEXT: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: work.top entity t.vhd
-- CHECK-NEXT: work.top(rtl) architecture t.vhd
-- CHECK-NEXT: constant work.top(rtl).c_foreign : deferred (call)
-- CHECK-NEXT: constant work.top(rtl).c_in_a_body : deferred (call)
-- CHECK-NEXT: constant work.top(rtl).c_own_attribute = 2
-- CHECK-NEXT: constant work.top(rtl).c_no_overload = 2
-- CHECK-NEXT: constant work.top(rtl).c_overload : deferred (call)
-- CHECK-NEXT: constant work.top(rtl).c_operator : deferred (call)
-- CHECK-NEXT: constant work.top(rtl).c_in_a_chain : deferred (call)
-- CHECK-NEXT: constant work.top(rtl).c_alias : deferred (call)
-- CHECK-NEXT: constant work.top(rtl).c_generic : deferred (call)
-- CHECK-NEXT: constant work.top(rtl).c_generic_other = 2
-- CHECK-NEXT: constant work.top(rtl).c_package_instance : deferred (call)
-- CHECK-NEXT: constant work.top(rtl).c_package_instance_other = 4
-- CHECK-NEXT: constant work.top(rtl).c_instance : deferred (call)
-- CHECK-NEXT: constant work.top(rtl).c_instance_other = 2
-- CHECK-NEXT: constant work.top(rtl).c_procedure : deferred (call)
-- CHECK-NEXT: constant work.top(rtl).c_method : deferred (call)
-- CHECK-NEXT: constant work.top(rtl).c_method_other = 8
-- CHECK-NEXT: constant work.top(rtl).c_not_called = false
-- CHECK-NEXT: constant work.top(rtl).c_now : deferred (call)
-- CHECK-NEXT: constant work.top(rtl).c_resolution = 1 fs
-- CHECK-NEXT: work.user package t.vhd
-- CHECK-NEXT: work.user package body t.vhd
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (function op(x : integer) return integer);
  function via(x : integer) return integer;
end package;
package body gp is
  function via(x : integer) return integer is begin return op(x); end function;
end package body;
package fp is
  generic (n : integer);
  function f(x : integer) return integer;
  function g(x : integer) return integer;
  attribute foreign of f : function is "lib f";
end package;
package body fp is
  function f(x : integer) return integer is begin return x + n; end function;
  function g(x : integer) return integer is begin return x + n; end function;
end package body;
package own is
  attribute foreign : string;
  function f(x : integer) return integer;
  attribute foreign of f : function is "not that of STANDARD";
end package;
package body own is
  function f(x : integer) return integer is begin return x + 1; end function;
end package body;
package p is
  function f(x : integer) return integer;
  function g(x : integer) return integer;
  attribute foreign of f : function is "lib f";
end package;
package body p is
  function f(x : integer) return integer is begin return x + 1; end function;
  function g(x : integer) return integer is begin return f(x); end function;
end package body;
package user is
  function l(x : integer) return integer;
  function k(x : integer) return integer;
  function k(x : bit) return integer;
  attribute foreign of l : function is "lib l";
  attribute foreign of k [bit return integer] : function is "lib k";
  function "+"(a, b : bit) return integer;
  attribute foreign of "+" [bit, bit return integer] : function is "lib plus";
  function through_procedure return integer;
  type box is protected
    impure function m return integer;
    impure function n return integer;
    attribute foreign of m : function is "lib m";
  end protected;
  impure function through_method return integer;
  impure function through_other_method return integer;
end package;
package body user is
  function l(x : integer) return integer is begin return x + 1; end function;
  function k(x : integer) return integer is begin return x + 1; end function;
  function k(x : bit) return integer is begin return 7; end function;
  function "+"(a, b : bit) return integer is begin return 5; end function;
  function through_procedure return integer is
    procedure q(o : out integer) is begin o := 4; end procedure;
    attribute foreign of q : procedure is "lib q";
    variable v : integer;
  begin
    q(v);
    return v;
  end function;
  type box is protected body
    impure function m return integer is begin return 9; end function;
    impure function n return integer is begin return 8; end function;
  end protected body;
  impure function through_method return integer is
    variable b : box;
  begin
    return b.m;
  end function;
  impure function through_other_method return integer is
    variable b : box;
  begin
    return b.n;
  end function;
end package body;
use work.user.all;
entity top is
end entity;
architecture rtl of top is
  package of_foreign is new work.gp generic map (op => l);
  package of_other is new work.gp generic map (op => work.own.f);
  package fi is new work.fp generic map (n => 3);
  function u generic (n : integer) parameter (x : integer) return integer is
  begin
    return x + n;
  end function;
  function foreign_instance is new u generic map (n => 1);
  function other_instance is new u generic map (n => 1);
  attribute foreign of foreign_instance : function is "lib u";
  alias al is l [integer return integer];
  constant c_foreign : integer := work.p.f(1);
  constant c_in_a_body : integer := work.p.g(1);
  constant c_own_attribute : integer := work.own.f(1);
  constant c_no_overload : integer := k(1);
  constant c_overload : integer := k('1');
  constant c_operator : integer := '1' + '0';
  constant c_in_a_chain : integer := l(1) + 1 + 2;
  constant c_alias : integer := al(1);
  constant c_generic : integer := of_foreign.via(1);
  constant c_generic_other : integer := of_other.via(1);
  constant c_package_instance : integer := fi.f(1);
  constant c_package_instance_other : integer := fi.g(1);
  constant c_instance : integer := foreign_instance(1);
  constant c_instance_other : integer := other_instance(1);
  constant c_procedure : integer := through_procedure;
  constant c_method : integer := through_method;
  constant c_method_other : integer := through_other_method;
  constant c_not_called : boolean := false and l(1) = 2;
  constant c_now : time := now;
  constant c_resolution : time := std.env.resolution_limit;
begin
end architecture;
