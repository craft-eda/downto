-- A function that reads each input in an iteration of its own is not called for
-- each order: the values of its variables after each number of inputs tell the same.
-- Any other has a limit on the number of sources (WS-10, WS-15).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: sources of w: item 0, item 6, item 12, item 18, item 24, item 30, item 36, item 42, item 48, item 54, item 60, item 66, item 72, item 77, item 82, item 87, item 92, item 97, item 102, item 107, item 112, item 117, item 122, item 127; by work.p.wired[work.p.bits return std.standard.bit]
-- CHECK-NEXT: 0: '0', '0' to 0, '1' to 1
-- CHECK-NEXT: 1: '1', '0' '1' to 1
-- CHECK-NEXT: sources of x: item 1, item 7, item 13, item 19, item 25, item 31, item 37, item 43, item 49, item 55, item 61, item 67, item 73, item 78, item 83, item 88, item 93, item 98, item 103, item 108, item 113, item 118, item 123, item 128; by work.p.parity[work.p.bits return std.standard.bit]
-- CHECK-NEXT: 0: '0', '0' to 0, '1' to 1
-- CHECK-NEXT: 1: '1', '1' to 0, '0' to 1
-- CHECK-NEXT: sources of l: item 2, item 8, item 14, item 20, item 26, item 32, item 38, item 44, item 50, item 56, item 62, item 68, item 74, item 79, item 84, item 89, item 94, item 99, item 104, item 109, item 114, item 119, item 124, item 129; refused
-- CHECK-NEXT: sources of h: item 5, item 11, item 17, item 23, item 29, item 35, item 41, item 47, item 53, item 59, item 65, item 71; by work.p.half[work.p.bits return std.standard.bit]
-- CHECK-NEXT: 0: nothing, '0' to 1, '1' to 2
-- CHECK-NEXT: 1: nothing, '0' '1' to 3
-- CHECK-NEXT: 2: nothing, '0' to 3, '1' to 4
-- CHECK-NEXT: 3: '0', '0' '1' to 3
-- CHECK-NEXT: 4: '0', '0' to 3, '1' to 5
-- CHECK-NEXT: 5: '0', '0' to 3, '1' to 6
-- CHECK-NEXT: 6: '0', '0' to 3, '1' to 7
-- CHECK-NEXT: 7: '0', '0' to 3, '1' to 8
-- CHECK-NEXT: 8: '0', '0' to 3, '1' to 9
-- CHECK-NEXT: 9: '0', '0' to 3, '1' to 10
-- CHECK-NEXT: 10: '0', '0' to 3, '1' to 11
-- CHECK-NEXT: 11: '0', '0' to 3, '1' to 12
-- CHECK-NEXT: 12: '0', '0' to 3, '1' to 13
-- CHECK-NEXT: 13: '0', '0' to 3, '1' to 14
-- CHECK-NEXT: 14: '1'
-- CHECK-NEXT: sources of u: item 3, item 9, item 15, item 21, item 27, item 33, item 39, item 45, item 51, item 57, item 63, item 69, item 75, item 80, item 85, item 90, item 95, item 100, item 105, item 110, item 115, item 120, item 125, item 130; by work.p.zero[work.p.bits return std.standard.bit]
-- CHECK-NEXT: 0: '1', '1' to 0, '0' to 1
-- CHECK-NEXT: 1: '0', '0' '1' to 1
-- CHECK-NEXT: sources of y: item 4, item 10, item 16, item 22, item 28, item 34, item 40, item 46, item 52, item 58, item 64, item 70, item 76, item 81, item 86, item 91, item 96, item 101, item 106, item 111, item 116, item 121, item 126, item 131; refused
-- CHECK-NEXT: signal l: refused (resolution) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.last[work.p.bits return std.standard.bit], which depends on the order of its sources, which the text leaves open (LRM 4.6, 14.7.3.2)
-- CHECK-NEXT: signal y: refused (limit) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.by_alias[work.p.bits return std.standard.bit], and to try it for every choice of values takes more than 1048576 steps
-- FILE: t.vhd
package p is
  type bits is array (natural range <>) of bit;
  function wired(s : bits) return bit;
  function parity(s : bits) return bit;
  function last(s : bits) return bit;
  function half(s : bits) return bit;
  function zero(s : bits) return bit;
  function by_alias(s : bits) return bit;
end package;
package body p is
  function wired(s : bits) return bit is
    variable r : bit := '0';
  begin
    if s'length = 1 then return s(s'low); end if;
    for i in s'reverse_range loop r := r or s(i); end loop;
    return r;
  end function;
  function parity(s : bits) return bit is
    variable r : bit := '0';
  begin
    for i in s'range loop r := r xor s(i); end loop;
    return r;
  end function;
  function last(s : bits) return bit is
    variable r : bit := '0';
  begin
    for i in s'range loop r := s(i); end loop;
    return r;
  end function;
  -- It has the position in its state.
  function half(s : bits) return bit is
    variable n : natural := 0;
  begin
    for i in s'range loop
      if s(i) = '1' then n := n + 1; end if;
      if i = 11 and n = 12 then return '1'; end if;
    end loop;
    return '0';
  end function;
  function zero(s : bits) return bit is
    variable r : bit := '1';
  begin
    for i in s'range loop
      r := s(i);
      exit when r = '0';
    end loop;
    return r;
  end function;
  function by_alias(s : bits) return bit is
    alias t : bits(1 to s'length) is s;
  begin
    for i in t'range loop if t(i) = '1' then return '1'; end if; end loop;
    return '0';
  end function;
end package body;
use work.p.all;
entity top is port (a : in bit_vector(0 to 23)); end entity;
architecture rtl of top is
  signal w : wired bit;
  signal x : parity bit;
  signal l : last bit;
  signal h : half bit;
  signal u : zero bit;
  signal y : by_alias bit;
begin
  g : for i in a'range generate
    w <= a(i);
    x <= a(i);
    l <= a(i);
    u <= a(i);
    y <= a(i);
    t : if i < 12 generate h <= a(i); end generate;
  end generate;
end architecture;
