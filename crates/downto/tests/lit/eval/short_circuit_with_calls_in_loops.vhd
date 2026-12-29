-- A logical operator on BIT or BOOLEAN evaluates its right operand only for one
-- value of the left one (LRM 9.2.2), and both anew in each iteration of a loop,
-- also where an operand is or has a call.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.top(rtl) architecture t.vhd
-- CHECK-NEXT: constant work.top(rtl).o1 = '1'
-- CHECK-NEXT: constant work.top(rtl).o2 = '1'
-- CHECK-NEXT: constant work.top(rtl).o3 = '0'
-- CHECK-NEXT: constant work.top(rtl).a1 = '0'
-- CHECK-NEXT: constant work.top(rtl).a2 = '1'
-- CHECK-NEXT: constant work.top(rtl).n1 = '1'
-- CHECK-NEXT: constant work.top(rtl).n2 = '0'
-- CHECK-NEXT: constant work.top(rtl).r1 = '0'
-- CHECK-NEXT: constant work.top(rtl).r2 = '0'
-- CHECK-NEXT: constant work.top(rtl).t1 = '1'
-- CHECK-NEXT: constant work.top(rtl).t2 = '0'
-- CHECK-NEXT: constant work.top(rtl).b1 = '1'
-- CHECK-NEXT: constant work.top(rtl).b2 = '1'
-- CHECK-NEXT: constant work.top(rtl).w1 = true
-- CHECK-NEXT: constant work.top(rtl).w2 = false
-- CHECK-NEXT: constant work.top(rtl).c1 = 3
-- FILE: t.vhd
package p is
  function each_or (s : bit_vector) return bit;
  function each_and (s : bit_vector) return bit;
  function each_not (s : bit_vector) return bit;
  function each_nor (s : bit_vector) return bit;
  function nested (s : bit_vector) return bit;
  function both (s : bit_vector) return bit;
  function while_loop (s : bit_vector) return boolean;
  function in_condition (s : bit_vector) return natural;
end package;
package body p is
  function h (i : bit) return bit is begin return i; end function;
  function is_1 (i : bit) return boolean is begin return i = '1'; end function;
  function each_or (s : bit_vector) return bit is variable r : bit := '0'; begin
    for j in s'range loop r := r or h(s(j)); end loop; return r;
  end function;
  function each_and (s : bit_vector) return bit is variable r : bit := '1'; begin
    for j in s'range loop r := r and h(s(j)); end loop; return r;
  end function;
  function each_not (s : bit_vector) return bit is variable r : bit := '0'; begin
    for j in s'range loop r := r or not h(s(j)); end loop; return r;
  end function;
  function each_nor (s : bit_vector) return bit is variable r : bit := '0'; begin
    for j in s'range loop r := r nor h(s(j)); end loop; return r;
  end function;
  function nested (s : bit_vector) return bit is variable r : bit := '0'; begin
    for j in s'range loop r := r or (h(s(j)) and h(h(s(j)))); end loop; return r;
  end function;
  function both (s : bit_vector) return bit is variable r : bit := '0'; begin
    for j in s'range loop r := h(r) or h(s(j)); end loop; return r;
  end function;
  function while_loop (s : bit_vector) return boolean is
    variable j : natural := 0;
    variable r : boolean := false;
  begin
    while j < s'length loop r := r or is_1(s(j)); j := j + 1; end loop; return r;
  end function;
  function in_condition (s : bit_vector) return natural is
    variable r : boolean := false;
    variable n : natural := 0;
  begin
    for j in s'range loop
      if r or is_1(s(j)) then r := true; n := n + 1; end if;
    end loop;
    return n;
  end function;
end package body;
use work.p.all;
entity top is end entity;
architecture rtl of top is
  constant o1 : bit := each_or("10");
  constant o2 : bit := each_or("001");
  constant o3 : bit := each_or("000");
  constant a1 : bit := each_and("01");
  constant a2 : bit := each_and("111");
  constant n1 : bit := each_not("01");
  constant n2 : bit := each_not("11");
  constant r1 : bit := each_nor("00");
  constant r2 : bit := each_nor("100");
  constant t1 : bit := nested("10");
  constant t2 : bit := nested("00");
  constant b1 : bit := both("10");
  constant b2 : bit := both("010");
  constant w1 : boolean := while_loop("100");
  constant w2 : boolean := while_loop("000");
  constant c1 : natural := in_condition("0100");
begin
end architecture;
