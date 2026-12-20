-- The suffix of a use clause may be a character literal (LRM 12.4). The
-- imported literal overloads STD.STANDARD's 'x' but not 'y' (LRM 4.5.3).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 54..58 work -> work@library
-- CHECK-NEXT: 59..60 p -> work.p@package
-- CHECK-NEXT: 61..64 'x' -> work.p.'x'@literal
-- CHECK-NEXT: 90..99 character -> std.standard.character@type
-- CHECK-NEXT: 103..106 'x' -> overloaded(2)
-- CHECK-NEXT: 112..121 character -> std.standard.character@type
-- CHECK-NEXT: 125..128 'y' -> std.standard.'y'@literal
-- FILE: e.vhd
package p is
  type t is ('x', 'y');
end package;
use work.p.'x';
entity e is
  port (q : character := 'x'; r : character := 'y');
end entity;
