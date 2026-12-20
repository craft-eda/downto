-- A resolution indication names a resolution function (LRM 6.3, 4.6); in
-- parentheses before an array subtype it resolves the elements.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.pkg package e.vhd
-- CHECK-NEXT: 41..51 bit_vector -> std.standard.bit_vector@type
-- CHECK-NEXT: 60..63 bit -> std.standard.bit@type
-- CHECK-NEXT: 83..93 resolve_fn -> work.pkg.resolve_fn@function
-- CHECK-NEXT: 94..97 bit -> std.standard.bit@type
-- CHECK-NEXT: 121..128 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 142..146 rbit -> work.pkg.rbit@subtype
-- CHECK-NEXT: 167..177 resolve_fn -> work.pkg.resolve_fn@function
-- CHECK-NEXT: 179..189 bit_vector -> std.standard.bit_vector@type
-- FILE: e.vhd
package pkg is
  function resolve_fn(v : bit_vector) return bit;
  subtype rbit is resolve_fn bit;
  type rvec is array (natural range <>) of rbit;
  subtype evec is (resolve_fn) bit_vector;
end package;
