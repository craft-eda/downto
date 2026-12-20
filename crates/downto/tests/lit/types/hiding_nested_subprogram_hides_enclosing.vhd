-- A subprogram declared inside another subprogram's body hides a
-- homograph of the enclosing subprogram's body and of the package
-- (LRM 12.3). The parameter names differ from those of the package's g,
-- since a body with the same names would complete its specification.
-- RUN: downto types --overloads g t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: function work.p.g : [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: parameter work.p.g.x : std.standard.integer
-- CHECK-NEXT: function work.p.outer : [return std.standard.integer]
-- CHECK-NEXT: overloads g
-- CHECK-NEXT: visible work.p.g [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: function work.p(body).g : [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: parameter work.p(body).g.x : std.standard.integer
-- CHECK-NEXT: function work.p(body).outer : [return std.standard.integer]
-- CHECK-NEXT: overloads g in work.p(body).g
-- CHECK-NEXT: visible work.p.g [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: function work.p(body).outer.g : [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: parameter work.p(body).outer.g.y : std.standard.integer
-- CHECK-NEXT: overloads g in work.p(body).outer
-- CHECK-NEXT: hidden work.p.g [std.standard.integer return std.standard.integer] by work.p(body).outer.g
-- CHECK-NEXT: visible work.p(body).outer.g [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: function work.p(body).outer.g.g : [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: parameter work.p(body).outer.g.g.z : std.standard.integer
-- CHECK-NEXT: overloads g in work.p(body).outer.g
-- CHECK-NEXT: hidden work.p(body).outer.g [std.standard.integer return std.standard.integer] by work.p(body).outer.g.g
-- CHECK-NEXT: hidden work.p.g [std.standard.integer return std.standard.integer] by work.p(body).outer.g.g
-- CHECK-NEXT: visible work.p(body).outer.g.g [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: overloads g in work.p(body).outer.g.g
-- CHECK-NEXT: hidden work.p(body).outer.g [std.standard.integer return std.standard.integer] by work.p(body).outer.g.g
-- CHECK-NEXT: hidden work.p.g [std.standard.integer return std.standard.integer] by work.p(body).outer.g.g
-- CHECK-NEXT: visible work.p(body).outer.g.g [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: overloads g
-- CHECK-NEXT: visible work.p.g [std.standard.integer return std.standard.integer]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function g(x : integer) return integer;
  function outer return integer;
end;
package body p is
  function g(x : integer) return integer is begin return x; end function;
  function outer return integer is
    function g(y : integer) return integer is
      function g(z : integer) return integer is begin return z + 2; end function;
    begin
      return g(y) + 1;
    end function;
  begin
    return g(1);
  end function;
end;
