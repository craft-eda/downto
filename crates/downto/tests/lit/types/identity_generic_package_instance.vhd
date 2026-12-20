-- Each instance of a generic package declares its own copies of the
-- uninstantiated package's declarations (LRM 4.9); their types are
-- identified by the declaration and the instance.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.gp package t.vhd
-- CHECK-NEXT: generic work.gp.n : std.standard.natural (base std.standard.integer)
-- CHECK-NEXT: type work.gp.arr : array (0 to n : std.standard.integer) of std.standard.bit
-- CHECK-NEXT: implicit "=" [work.gp.arr, work.gp.arr return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.gp.arr, work.gp.arr return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.gp.arr, work.gp.arr return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.gp.arr, work.gp.arr return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.gp.arr, work.gp.arr return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.gp.arr, work.gp.arr return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.gp.arr, work.gp.arr return work.gp.arr]
-- CHECK-NEXT: implicit "&" [work.gp.arr, std.standard.bit return work.gp.arr]
-- CHECK-NEXT: implicit "&" [std.standard.bit, work.gp.arr return work.gp.arr]
-- CHECK-NEXT: implicit "&" [std.standard.bit, std.standard.bit return work.gp.arr]
-- CHECK-NEXT: implicit minimum [work.gp.arr, work.gp.arr return work.gp.arr]
-- CHECK-NEXT: implicit maximum [work.gp.arr, work.gp.arr return work.gp.arr]
-- CHECK-NEXT: implicit minimum [work.gp.arr return std.standard.bit]
-- CHECK-NEXT: implicit maximum [work.gp.arr return std.standard.bit]
-- CHECK-NEXT: implicit "and" [work.gp.arr, work.gp.arr return work.gp.arr]
-- CHECK-NEXT: implicit "or" [work.gp.arr, work.gp.arr return work.gp.arr]
-- CHECK-NEXT: implicit "nand" [work.gp.arr, work.gp.arr return work.gp.arr]
-- CHECK-NEXT: implicit "nor" [work.gp.arr, work.gp.arr return work.gp.arr]
-- CHECK-NEXT: implicit "xor" [work.gp.arr, work.gp.arr return work.gp.arr]
-- CHECK-NEXT: implicit "xnor" [work.gp.arr, work.gp.arr return work.gp.arr]
-- CHECK-NEXT: implicit "and" [work.gp.arr, std.standard.bit return work.gp.arr]
-- CHECK-NEXT: implicit "or" [work.gp.arr, std.standard.bit return work.gp.arr]
-- CHECK-NEXT: implicit "nand" [work.gp.arr, std.standard.bit return work.gp.arr]
-- CHECK-NEXT: implicit "nor" [work.gp.arr, std.standard.bit return work.gp.arr]
-- CHECK-NEXT: implicit "xor" [work.gp.arr, std.standard.bit return work.gp.arr]
-- CHECK-NEXT: implicit "xnor" [work.gp.arr, std.standard.bit return work.gp.arr]
-- CHECK-NEXT: implicit "and" [std.standard.bit, work.gp.arr return work.gp.arr]
-- CHECK-NEXT: implicit "or" [std.standard.bit, work.gp.arr return work.gp.arr]
-- CHECK-NEXT: implicit "nand" [std.standard.bit, work.gp.arr return work.gp.arr]
-- CHECK-NEXT: implicit "nor" [std.standard.bit, work.gp.arr return work.gp.arr]
-- CHECK-NEXT: implicit "xor" [std.standard.bit, work.gp.arr return work.gp.arr]
-- CHECK-NEXT: implicit "xnor" [std.standard.bit, work.gp.arr return work.gp.arr]
-- CHECK-NEXT: implicit "not" [work.gp.arr return work.gp.arr]
-- CHECK-NEXT: implicit "and" [work.gp.arr return std.standard.bit]
-- CHECK-NEXT: implicit "or" [work.gp.arr return std.standard.bit]
-- CHECK-NEXT: implicit "nand" [work.gp.arr return std.standard.bit]
-- CHECK-NEXT: implicit "nor" [work.gp.arr return std.standard.bit]
-- CHECK-NEXT: implicit "xor" [work.gp.arr return std.standard.bit]
-- CHECK-NEXT: implicit "xnor" [work.gp.arr return std.standard.bit]
-- CHECK-NEXT: implicit "sll" [work.gp.arr, std.standard.integer return work.gp.arr]
-- CHECK-NEXT: implicit "srl" [work.gp.arr, std.standard.integer return work.gp.arr]
-- CHECK-NEXT: implicit "sla" [work.gp.arr, std.standard.integer return work.gp.arr]
-- CHECK-NEXT: implicit "sra" [work.gp.arr, std.standard.integer return work.gp.arr]
-- CHECK-NEXT: implicit "rol" [work.gp.arr, std.standard.integer return work.gp.arr]
-- CHECK-NEXT: implicit "ror" [work.gp.arr, std.standard.integer return work.gp.arr]
-- CHECK-NEXT: implicit "?=" [work.gp.arr, work.gp.arr return std.standard.bit]
-- CHECK-NEXT: implicit "?/=" [work.gp.arr, work.gp.arr return std.standard.bit]
-- CHECK-NEXT: implicit to_string [work.gp.arr return std.standard.string]
-- CHECK-NEXT: work.i1 package instance t.vhd
-- CHECK-NEXT: work.i2 package instance t.vhd
-- CHECK-NEXT: work.q package t.vhd
-- CHECK-NEXT: constant work.q.c : work.i1.arr
-- CHECK-NEXT: constant work.q.d : work.i2.arr
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (n : natural);
  type arr is array (0 to n) of bit;
end;
package i1 is new work.gp generic map (n => 3);
package i2 is new work.gp generic map (n => 4);
use work.i1.all;
package q is
  constant c : work.i1.arr := (others => '0');
  constant d : work.i2.arr := (others => '0');
end;
