-- A type on a cycle through an incomplete type (LRM 5.4.2) that
-- in a generic package is used through an instance of it in another package.
-- The cycle is reported once (DT0306); what is defined through it is of
-- unknown class and reports nothing more (LRM 9.4).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.gp package t.vhd
-- CHECK-NEXT:   generic n : global subtype local
-- CHECK-NEXT:   40..41 1 : local
-- CHECK-NEXT:   type b : subtype unknown
-- CHECK-NEXT:   73..79 0 to n : global
-- CHECK-NEXT:   73..74 0 : local
-- CHECK-NEXT:   78..79 n : global
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   type a : subtype unknown
-- CHECK-NEXT:   106..112 0 to 1 : local
-- CHECK-NEXT:   106..107 0 : local
-- CHECK-NEXT:   111..112 1 : local
-- CHECK-NEXT: work.ip package instance t.vhd
-- CHECK-NEXT: work.q package t.vhd
-- CHECK-NEXT:   subtype s3 : subtype unknown
-- CHECK-NEXT:   type r3 : subtype unknown
-- CHECK-NEXT:   211..225 0 to s3'length : unknown
-- CHECK-NEXT:   211..212 0 : local
-- CHECK-NEXT:   216..225 s3'length : unknown
-- CHECK-NEXT: t.vhd:84..85: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (n : natural := 1);
  type a;
  type b is array (0 to n) of a;
  type a is array (0 to 1) of b;
end;
package ip is new work.gp;
package q is
  subtype s3 is work.ip.b;
  type r3 is range 0 to s3'length;
end;
