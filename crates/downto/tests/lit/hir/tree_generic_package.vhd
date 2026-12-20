-- A generic package lists its generics; a generic map in its header is a region of its own.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.gp package p.vhd
-- CHECK-NEXT: 0 generics
-- CHECK-NEXT: 0 type t
-- CHECK-NEXT: 1 implicit t
-- CHECK-NEXT: 2 constant width in : (subtype natural) := 8
-- CHECK-NEXT: 3 function to_t return t
-- CHECK-NEXT: 0 parameters
-- CHECK-NEXT: 0 constant x in : (subtype integer)
-- CHECK-NEXT: 1 constant w : (subtype natural) := width
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package gp is
  generic (
    type t;
    width : natural := 8;
    function to_t (x : integer) return t
  );
  constant w : natural := width;
end package;
