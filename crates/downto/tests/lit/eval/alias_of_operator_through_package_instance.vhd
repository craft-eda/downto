-- An alias of an operator or a literal denotes the operation its signature
-- selects (LRM 6.6.3), and in an instance that of the instance's own type (LRM
-- 4.9), whatever operations the type has there beside those it has in the
-- generic package: an array of a generic type has fewer than one of a discrete
-- type (LRM 5.3.2.4, 9.2.3, 9.2.5). Predefined and declared operators, through
-- an instance and through an instance declared in one.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: constant work.u1.c01 = true
-- CHECK-NEXT: constant work.u1.c02 = false
-- CHECK-NEXT: constant work.u1.c03 = true
-- CHECK-NEXT: constant work.u1.c04 = false
-- CHECK-NEXT: constant work.u1.c05 = (1, 2, 1, 2) (0 to 3)
-- CHECK-NEXT: constant work.u1.c06 = (1, 2, 1) (0 to 2)
-- CHECK-NEXT: constant work.u1.c07 = (2, 1, 2) (0 to 2)
-- CHECK-NEXT: constant work.u1.c08 = (1, 2) (0 to 1)
-- CHECK-NEXT: constant work.u1.c09 = (1, 2, 1, 2) (0 to 3)
-- CHECK-NEXT: constant work.u1.c10 = false
-- CHECK-NEXT: constant work.u1.c11 = true
-- CHECK-NEXT: constant work.u1.c12 = true
-- CHECK-NEXT: constant work.u1.c13 = true
-- CHECK-NEXT: constant work.u1.c14 = false
-- CHECK-NEXT: constant work.u1.c15 = false
-- CHECK-NEXT: constant work.u1.c16 = 'g'
-- CHECK-NEXT: constant work.u1.c17 = blue
-- CHECK-NEXT: constant work.u1.c18 = true
-- CHECK-NEXT: constant work.u1.c19 = false
-- CHECK-NEXT: constant work.u1.c20 = ('r', 'g', 'r', blue) (0 to 3)
-- CHECK-NEXT: constant work.u1.c21 = 10
-- CHECK-NEXT: constant work.u1.c22 = 4
-- CHECK-NEXT: constant work.u1.c23 = -7
-- CHECK-NEXT: constant work.u1.c24 = 7
-- CHECK-NEXT: constant work.u1.c25 = 21
-- CHECK-NEXT: constant work.u1.c26 = 2
-- CHECK-NEXT: constant work.u1.c27 = 1
-- CHECK-NEXT: constant work.u1.c28 = 1
-- CHECK-NEXT: constant work.u1.c29 = 7
-- CHECK-NEXT: constant work.u1.c30 = 9
-- CHECK-NEXT: constant work.u1.c31 = 3.5
-- CHECK-NEXT: constant work.u1.c32 = 3.0
-- CHECK-NEXT: constant work.u1.c33 = "1100" (0 to 3)
-- CHECK-NEXT: constant work.u1.c34 = "0001" (0 to 3)
-- CHECK-NEXT: constant work.u1.c35 = "0111" (0 to 3)
-- CHECK-NEXT: constant work.u1.c36 = "1110" (0 to 3)
-- CHECK-NEXT: constant work.u1.c37 = "1000" (0 to 3)
-- CHECK-NEXT: constant work.u1.c38 = "0110" (0 to 3)
-- CHECK-NEXT: constant work.u1.c39 = "1001" (0 to 3)
-- CHECK-NEXT: constant work.u1.c40 = '1'
-- CHECK-NEXT: constant work.u1.c41 = "0010" (0 to 3)
-- CHECK-NEXT: constant work.u1.c42 = "0100" (0 to 3)
-- CHECK-NEXT: constant work.u1.c43 = "0011" (0 to 3)
-- CHECK-NEXT: constant work.u1.c44 = "1100" (0 to 3)
-- CHECK-NEXT: constant work.u1.c45 = "0011" (0 to 3)
-- CHECK-NEXT: constant work.u1.c46 = "1100" (0 to 3)
-- CHECK-NEXT: constant work.u1.c47 = '1'
-- CHECK-NEXT: constant work.u1.c48 = 11 u1
-- CHECK-NEXT: constant work.u1.c49 = 30 u1
-- CHECK-NEXT: constant work.u1.c50 = 5 u1
-- CHECK-NEXT: constant work.u1.c51 = o2
-- CHECK-NEXT: constant work.u1.c52 = o2
-- CHECK-NEXT: constant work.u1.c53 = o1
-- CHECK: constant work.u2.c01 = true
-- CHECK-NEXT: constant work.u2.c02 = false
-- CHECK-NEXT: constant work.u2.c03 = true
-- CHECK-NEXT: constant work.u2.c04 = false
-- CHECK-NEXT: constant work.u2.c05 = "0101" (0 to 3)
-- CHECK-NEXT: constant work.u2.c06 = "010" (0 to 2)
-- CHECK-NEXT: constant work.u2.c07 = "101" (0 to 2)
-- CHECK-NEXT: constant work.u2.c08 = "01" (0 to 1)
-- CHECK-NEXT: constant work.u2.c09 = "0101" (0 to 3)
-- CHECK-NEXT: constant work.u2.c10 = false
-- CHECK-NEXT: constant work.u2.c11 = true
-- CHECK-NEXT: constant work.u2.c12 = true
-- CHECK-NEXT: constant work.u2.c13 = true
-- CHECK-NEXT: constant work.u2.c14 = false
-- CHECK-NEXT: constant work.u2.c15 = false
-- CHECK-NEXT: constant work.u2.c16 = 'g'
-- CHECK-NEXT: constant work.u2.c17 = blue
-- CHECK-NEXT: constant work.u2.c18 = true
-- CHECK-NEXT: constant work.u2.c19 = false
-- CHECK-NEXT: constant work.u2.c20 = ('r', 'g', 'r', blue) (0 to 3)
-- CHECK-NEXT: constant work.u2.c21 = 10
-- CHECK-NEXT: constant work.u2.c22 = 4
-- CHECK-NEXT: constant work.u2.c23 = -7
-- CHECK-NEXT: constant work.u2.c24 = 7
-- CHECK-NEXT: constant work.u2.c25 = 21
-- CHECK-NEXT: constant work.u2.c26 = 2
-- CHECK-NEXT: constant work.u2.c27 = 1
-- CHECK-NEXT: constant work.u2.c28 = 1
-- CHECK-NEXT: constant work.u2.c29 = 7
-- CHECK-NEXT: constant work.u2.c30 = 9
-- CHECK-NEXT: constant work.u2.c31 = 3.5
-- CHECK-NEXT: constant work.u2.c32 = 3.0
-- CHECK-NEXT: constant work.u2.c33 = "1100" (0 to 3)
-- CHECK-NEXT: constant work.u2.c34 = "0001" (0 to 3)
-- CHECK-NEXT: constant work.u2.c35 = "0111" (0 to 3)
-- CHECK-NEXT: constant work.u2.c36 = "1110" (0 to 3)
-- CHECK-NEXT: constant work.u2.c37 = "1000" (0 to 3)
-- CHECK-NEXT: constant work.u2.c38 = "0110" (0 to 3)
-- CHECK-NEXT: constant work.u2.c39 = "1001" (0 to 3)
-- CHECK-NEXT: constant work.u2.c40 = '1'
-- CHECK-NEXT: constant work.u2.c41 = "0010" (0 to 3)
-- CHECK-NEXT: constant work.u2.c42 = "0100" (0 to 3)
-- CHECK-NEXT: constant work.u2.c43 = "0011" (0 to 3)
-- CHECK-NEXT: constant work.u2.c44 = "1100" (0 to 3)
-- CHECK-NEXT: constant work.u2.c45 = "0011" (0 to 3)
-- CHECK-NEXT: constant work.u2.c46 = "1100" (0 to 3)
-- CHECK-NEXT: constant work.u2.c47 = '1'
-- CHECK-NEXT: constant work.u2.c48 = 11 u1
-- CHECK-NEXT: constant work.u2.c49 = 30 u1
-- CHECK-NEXT: constant work.u2.c50 = 5 u1
-- CHECK-NEXT: constant work.u2.c51 = o2
-- CHECK-NEXT: constant work.u2.c52 = o2
-- CHECK-NEXT: constant work.u2.c53 = o1
-- FILE: t.vhd
package g is
  generic (type t; a, b : t);
  type arr is array (natural range <>) of t;
  type enum is ('r', 'g', blue);
  type enums is array (natural range <>) of enum;
  type rec is record x : t; end record;
  type int is range -100 to 100;
  type flt is range -100.0 to 100.0;
  type bits is array (natural range <>) of bit;
  type phys is range 0 to 1000 units u1; u10 = 10 u1; end units;
  type own is (o1, o2);
  function "and" (l, r : own) return own;
  function "-" (l : own) return own;
  alias t_eq is "="[t, t return boolean];
  alias t_ne is "/="[t, t return boolean];
  alias a_eq is "="[arr, arr return boolean];
  alias a_ne is "/="[arr, arr return boolean];
  alias aa is "&"[arr, arr return arr];
  alias ae is "&"[arr, t return arr];
  alias ea is "&"[t, arr return arr];
  alias ee is "&"[t, t return arr];
  alias "+" is "&"[arr, arr return arr];
  alias r_eq is "="[rec, rec return boolean];
  alias r_ne is "/="[rec, rec return boolean];
  alias e_lt is "<"[enum, enum return boolean];
  alias e_le is "<="[enum, enum return boolean];
  alias e_gt is ">"[enum, enum return boolean];
  alias e_ge is ">="[enum, enum return boolean];
  alias e_min is minimum[enum, enum return enum];
  alias e_max is maximum[enum, enum return enum];
  alias s_lt is "<"[enums, enums return boolean];
  alias s_ge is ">="[enums, enums return boolean];
  alias s_cat is "&"[enums, enums return enums];
  alias i_add is "+"[int, int return int];
  alias i_sub is "-"[int, int return int];
  alias i_neg is "-"[int return int];
  alias i_pos is "+"[int return int];
  alias i_mul is "*"[int, int return int];
  alias i_div is "/"[int, int return int];
  alias i_mod is "mod"[int, int return int];
  alias i_rem is "rem"[int, int return int];
  alias i_abs is "abs"[int return int];
  alias i_pow is "**"[int, integer return int];
  alias f_add is "+"[flt, flt return flt];
  alias f_mul is "*"[flt, flt return flt];
  alias b_not is "not"[bits return bits];
  alias b_and is "and"[bits, bits return bits];
  alias b_or is "or"[bits, bits return bits];
  alias b_nand is "nand"[bits, bits return bits];
  alias b_nor is "nor"[bits, bits return bits];
  alias b_xor is "xor"[bits, bits return bits];
  alias b_xnor is "xnor"[bits, bits return bits];
  alias b_red is "xor"[bits return bit];
  alias b_sll is "sll"[bits, integer return bits];
  alias b_srl is "srl"[bits, integer return bits];
  alias b_sla is "sla"[bits, integer return bits];
  alias b_sra is "sra"[bits, integer return bits];
  alias b_rol is "rol"[bits, integer return bits];
  alias b_ror is "ror"[bits, integer return bits];
  alias b_mlt is "?="[bits, bits return bit];
  alias p_add is "+"[phys, phys return phys];
  alias p_mul is "*"[phys, integer return phys];
  alias p_div is "/"[phys, integer return phys];
  alias o_and is "and"[own, own return own];
  alias o_neg is "-"[own return own];
  alias "or" is "and"[own, own return own];
  alias red is 'r'[return enum];
  alias 'x' is 'g'[return enum];
  alias bl is blue[return enum];
end package;
package body g is
  function "and" (l, r : own) return own is begin if l = o2 and r = o2 then return o2; end if; return o1; end function;
  function "-" (l : own) return own is begin if l = o1 then return o2; end if; return o1; end function;
end package body;
package around is
  generic (type t; a, b : t);
  package i is new work.g generic map (t => t, a => a, b => b);
end package;
package gi is new work.g generic map (t => integer, a => 1, b => 2);
package gc is new work.around generic map (t => bit, a => '0', b => '1');
package u1 is
  constant c01 : boolean := work.gi.t_eq(1, 1);
  constant c02 : boolean := work.gi.t_ne(1, 1);
  constant c03 : boolean := work.gi.a_eq((1, 2), (1, 2));
  constant c04 : boolean := work.gi.a_ne((1, 2), (1, 2));
  constant c05 : work.gi.arr := work.gi.aa((1, 2), (1, 2));
  constant c06 : work.gi.arr := work.gi.ae((1, 2), 1);
  constant c07 : work.gi.arr := work.gi.ea(2, (1, 2));
  constant c08 : work.gi.arr := work.gi.ee(1, 2);
  constant c09 : work.gi.arr := work.gi."+"((1, 2), (1, 2));
  constant c10 : boolean := work.gi.r_eq((x => 1), (x => 2));
  constant c11 : boolean := work.gi.r_ne((x => 1), (x => 2));
  constant c12 : boolean := work.gi.e_lt(work.gi.red, work.gi.'x');
  constant c13 : boolean := work.gi.e_le(work.gi.red, work.gi.'x');
  constant c14 : boolean := work.gi.e_gt(work.gi.red, work.gi.'x');
  constant c15 : boolean := work.gi.e_ge(work.gi.red, work.gi.'x');
  constant c16 : work.gi.enum := work.gi.e_min(work.gi.bl, work.gi.'x');
  constant c17 : work.gi.enum := work.gi.e_max(work.gi.bl, work.gi.'x');
  constant c18 : boolean := work.gi.s_lt((work.gi.red, work.gi.'x'), (work.gi.red, work.gi.bl));
  constant c19 : boolean := work.gi.s_ge((work.gi.red, work.gi.'x'), (work.gi.red, work.gi.bl));
  constant c20 : work.gi.enums := work.gi.s_cat((work.gi.red, work.gi.'x'), (work.gi.red, work.gi.bl));
  constant c21 : work.gi.int := work.gi.i_add(7, 3);
  constant c22 : work.gi.int := work.gi.i_sub(7, 3);
  constant c23 : work.gi.int := work.gi.i_neg(7);
  constant c24 : work.gi.int := work.gi.i_pos(7);
  constant c25 : work.gi.int := work.gi.i_mul(7, 3);
  constant c26 : work.gi.int := work.gi.i_div(7, 3);
  constant c27 : work.gi.int := work.gi.i_mod(7, 3);
  constant c28 : work.gi.int := work.gi.i_rem(7, 3);
  constant c29 : work.gi.int := work.gi.i_abs(7);
  constant c30 : work.gi.int := work.gi.i_pow(3, 2);
  constant c31 : work.gi.flt := work.gi.f_add(1.5, 2.0);
  constant c32 : work.gi.flt := work.gi.f_mul(1.5, 2.0);
  constant c33 : work.gi.bits := work.gi.b_not("0011");
  constant c34 : work.gi.bits := work.gi.b_and("0011", "0101");
  constant c35 : work.gi.bits := work.gi.b_or("0011", "0101");
  constant c36 : work.gi.bits := work.gi.b_nand("0011", "0101");
  constant c37 : work.gi.bits := work.gi.b_nor("0011", "0101");
  constant c38 : work.gi.bits := work.gi.b_xor("0011", "0101");
  constant c39 : work.gi.bits := work.gi.b_xnor("0011", "0101");
  constant c40 : bit := work.gi.b_red("0111");
  constant c41 : work.gi.bits := work.gi.b_sll("1001", 1);
  constant c42 : work.gi.bits := work.gi.b_srl("1001", 1);
  constant c43 : work.gi.bits := work.gi.b_sla("1001", 1);
  constant c44 : work.gi.bits := work.gi.b_sra("1001", 1);
  constant c45 : work.gi.bits := work.gi.b_rol("1001", 1);
  constant c46 : work.gi.bits := work.gi.b_ror("1001", 1);
  constant c47 : bit := work.gi.b_mlt("0011", "0011");
  constant c48 : work.gi.phys := work.gi.p_add(work.gi.u1, work.gi.u10);
  constant c49 : work.gi.phys := work.gi.p_mul(work.gi.u10, 3);
  constant c50 : work.gi.phys := work.gi.p_div(work.gi.u10, 2);
  constant c51 : work.gi.own := work.gi.o_and(work.gi.o2, work.gi.o2);
  constant c52 : work.gi.own := work.gi.o_neg(work.gi.o1);
  constant c53 : work.gi.own := work.gi."or"(work.gi.o2, work.gi.o1);
end package;
package u2 is
  constant c01 : boolean := work.gc.i.t_eq('0', '0');
  constant c02 : boolean := work.gc.i.t_ne('0', '0');
  constant c03 : boolean := work.gc.i.a_eq(('0', '1'), ('0', '1'));
  constant c04 : boolean := work.gc.i.a_ne(('0', '1'), ('0', '1'));
  constant c05 : work.gc.i.arr := work.gc.i.aa(('0', '1'), ('0', '1'));
  constant c06 : work.gc.i.arr := work.gc.i.ae(('0', '1'), '0');
  constant c07 : work.gc.i.arr := work.gc.i.ea('1', ('0', '1'));
  constant c08 : work.gc.i.arr := work.gc.i.ee('0', '1');
  constant c09 : work.gc.i.arr := work.gc.i."+"(('0', '1'), ('0', '1'));
  constant c10 : boolean := work.gc.i.r_eq((x => '0'), (x => '1'));
  constant c11 : boolean := work.gc.i.r_ne((x => '0'), (x => '1'));
  constant c12 : boolean := work.gc.i.e_lt(work.gc.i.red, work.gc.i.'x');
  constant c13 : boolean := work.gc.i.e_le(work.gc.i.red, work.gc.i.'x');
  constant c14 : boolean := work.gc.i.e_gt(work.gc.i.red, work.gc.i.'x');
  constant c15 : boolean := work.gc.i.e_ge(work.gc.i.red, work.gc.i.'x');
  constant c16 : work.gc.i.enum := work.gc.i.e_min(work.gc.i.bl, work.gc.i.'x');
  constant c17 : work.gc.i.enum := work.gc.i.e_max(work.gc.i.bl, work.gc.i.'x');
  constant c18 : boolean := work.gc.i.s_lt((work.gc.i.red, work.gc.i.'x'), (work.gc.i.red, work.gc.i.bl));
  constant c19 : boolean := work.gc.i.s_ge((work.gc.i.red, work.gc.i.'x'), (work.gc.i.red, work.gc.i.bl));
  constant c20 : work.gc.i.enums := work.gc.i.s_cat((work.gc.i.red, work.gc.i.'x'), (work.gc.i.red, work.gc.i.bl));
  constant c21 : work.gc.i.int := work.gc.i.i_add(7, 3);
  constant c22 : work.gc.i.int := work.gc.i.i_sub(7, 3);
  constant c23 : work.gc.i.int := work.gc.i.i_neg(7);
  constant c24 : work.gc.i.int := work.gc.i.i_pos(7);
  constant c25 : work.gc.i.int := work.gc.i.i_mul(7, 3);
  constant c26 : work.gc.i.int := work.gc.i.i_div(7, 3);
  constant c27 : work.gc.i.int := work.gc.i.i_mod(7, 3);
  constant c28 : work.gc.i.int := work.gc.i.i_rem(7, 3);
  constant c29 : work.gc.i.int := work.gc.i.i_abs(7);
  constant c30 : work.gc.i.int := work.gc.i.i_pow(3, 2);
  constant c31 : work.gc.i.flt := work.gc.i.f_add(1.5, 2.0);
  constant c32 : work.gc.i.flt := work.gc.i.f_mul(1.5, 2.0);
  constant c33 : work.gc.i.bits := work.gc.i.b_not("0011");
  constant c34 : work.gc.i.bits := work.gc.i.b_and("0011", "0101");
  constant c35 : work.gc.i.bits := work.gc.i.b_or("0011", "0101");
  constant c36 : work.gc.i.bits := work.gc.i.b_nand("0011", "0101");
  constant c37 : work.gc.i.bits := work.gc.i.b_nor("0011", "0101");
  constant c38 : work.gc.i.bits := work.gc.i.b_xor("0011", "0101");
  constant c39 : work.gc.i.bits := work.gc.i.b_xnor("0011", "0101");
  constant c40 : bit := work.gc.i.b_red("0111");
  constant c41 : work.gc.i.bits := work.gc.i.b_sll("1001", 1);
  constant c42 : work.gc.i.bits := work.gc.i.b_srl("1001", 1);
  constant c43 : work.gc.i.bits := work.gc.i.b_sla("1001", 1);
  constant c44 : work.gc.i.bits := work.gc.i.b_sra("1001", 1);
  constant c45 : work.gc.i.bits := work.gc.i.b_rol("1001", 1);
  constant c46 : work.gc.i.bits := work.gc.i.b_ror("1001", 1);
  constant c47 : bit := work.gc.i.b_mlt("0011", "0011");
  constant c48 : work.gc.i.phys := work.gc.i.p_add(work.gc.i.u1, work.gc.i.u10);
  constant c49 : work.gc.i.phys := work.gc.i.p_mul(work.gc.i.u10, 3);
  constant c50 : work.gc.i.phys := work.gc.i.p_div(work.gc.i.u10, 2);
  constant c51 : work.gc.i.own := work.gc.i.o_and(work.gc.i.o2, work.gc.i.o2);
  constant c52 : work.gc.i.own := work.gc.i.o_neg(work.gc.i.o1);
  constant c53 : work.gc.i.own := work.gc.i."or"(work.gc.i.o2, work.gc.i.o1);
end package;
