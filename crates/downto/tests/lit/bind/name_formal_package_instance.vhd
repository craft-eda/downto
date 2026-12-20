-- The formals of a package instantiation's generic map denote the generics
-- of the uninstantiated package: a generic type, a generic subprogram and a
-- generic package (LRM 4.9, 6.5.7.2).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.conv_pkg package e.vhd
-- CHECK-NEXT: 126..129 bit -> std.standard.bit@type
-- CHECK-NEXT: 138..145 integer -> std.standard.integer@type
-- CHECK-NEXT: work.gp package e.vhd
-- CHECK-NEXT: 51..52 t -> work.gp.t@generic-type
-- CHECK-NEXT: 61..68 integer -> std.standard.integer@type
-- CHECK-NEXT: work.ip package instance e.vhd
-- CHECK-NEXT: 178..182 work -> work@library
-- CHECK-NEXT: 183..185 gp -> work.gp@package
-- CHECK-NEXT: 199..200 t -> formal work.gp.t@generic-type
-- CHECK-NEXT: 204..207 bit -> std.standard.bit@type
-- CHECK-NEXT: 209..213 conv -> formal work.gp.conv@generic-subprogram
-- CHECK-NEXT: 217..221 work -> work@library
-- CHECK-NEXT: 222..230 conv_pkg -> work.conv_pkg@package
-- CHECK-NEXT: 231..237 to_int -> work.conv_pkg.to_int@function
-- CHECK-NEXT: work.up package instance e.vhd
-- CHECK-NEXT: 342..346 work -> work@library
-- CHECK-NEXT: 347..351 user -> work.user@package
-- CHECK-NEXT: 365..366 p -> formal work.user.p@generic-package
-- CHECK-NEXT: 370..374 work -> work@library
-- CHECK-NEXT: 375..377 ip -> work.ip@package-instance
-- CHECK-NEXT: work.user package e.vhd
-- CHECK-NEXT: 284..288 work -> work@library
-- CHECK-NEXT: 289..291 gp -> work.gp@package
-- FILE: e.vhd
package gp is
  generic (type t; function conv(x : t) return integer);
end package;
package conv_pkg is
  function to_int(b : bit) return integer;
end package;
package ip is new work.gp generic map (t => bit, conv => work.conv_pkg.to_int);
package user is
  generic (package p is new work.gp generic map (<>));
end package;
package up is new work.user generic map (p => work.ip);
