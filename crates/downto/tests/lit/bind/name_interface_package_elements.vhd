-- With generic map (<>), the generics and declarations of an interface
-- package are visible through expanded names with the interface package as
-- prefix (LRM 6.5.5, 8.3).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.gp package e.vhd
-- CHECK-NEXT: 37..44 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 66..67 t -> work.gp.t@generic-type
-- CHECK-NEXT: 76..83 integer -> std.standard.integer@type
-- CHECK-NEXT: work.user package e.vhd
-- CHECK-NEXT: 142..146 work -> work@library
-- CHECK-NEXT: 147..149 gp -> work.gp@package
-- CHECK-NEXT: 187..194 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 198..199 p -> work.user.p@generic-package
-- CHECK-NEXT: 200..201 n -> work.user.p.n@generic
-- CHECK-NEXT: 224..225 p -> work.user.p@generic-package
-- CHECK-NEXT: 226..227 t -> work.user.p.t@generic-type
-- CHECK-NEXT: 236..243 integer -> std.standard.integer@type
-- CHECK-NEXT: work.user package body e.vhd
-- CHECK-NEXT: 300..301 p -> work.user.p@generic-package
-- CHECK-NEXT: 302..303 t -> work.user.p.t@generic-type
-- CHECK-NEXT: 312..319 integer -> std.standard.integer@type
-- CHECK-NEXT: 346..347 p -> work.user.p@generic-package
-- CHECK-NEXT: 348..351 get -> work.user.p.get@function
-- CHECK-NEXT: 352..353 v -> work.user(body).twice.v@parameter
-- FILE: e.vhd
package gp is
  generic (type t; n : natural);
  function get(v : t) return integer;
end package;
package user is
  generic (package p is new work.gp generic map (<>));
  constant size : natural := p.n;
  function twice(v : p.t) return integer;
end package;
package body user is
  function twice(v : p.t) return integer is
  begin
    return 2 * p.get(v);
  end function;
end package body;
