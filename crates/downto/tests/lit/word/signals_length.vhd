-- A resolution function may ask for the number of its inputs in any form. What it
-- gives is found by calls for each order, so a table has the results for just the
-- numbers of sources there can be, and a function that depends on the order for one
-- of these has none (WS-10, LRM 4.6, 14.7.3.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: sources of f3: item 0, item 1, item 2; by work.p.four[work.p.bits return std.standard.bit]
-- CHECK-NEXT: 0: '0', '0' to 0, '1' to 1
-- CHECK-NEXT: 1: '1', '0' '1' to 1
-- CHECK-NEXT: sources of f4: item 3, item 4, item 5, item 6; by work.p.four[work.p.bits return std.standard.bit]
-- CHECK-NEXT: 0: '0', '0' to 1, '1' to 2
-- CHECK-NEXT: 1: '0', '1' to 2, '0' to 3
-- CHECK-NEXT: 2: '1', '0' '1' to 2
-- CHECK-NEXT: 3: '0', '1' to 2, '0' to 4
-- CHECK-NEXT: 4: '0', '0' '1' to 2
-- CHECK-NEXT: sources of o3: item 7, item 8, item 9; by work.p.odd[work.p.bits return std.standard.bit]
-- CHECK-NEXT: 0: '0', '0' to 1, '1' to 2
-- CHECK-NEXT: 1: '1', '0' to 0, '1' to 3
-- CHECK-NEXT: 2: '0', '0' '1' to 3
-- CHECK-NEXT: 3: '1', '0' '1' to 0
-- CHECK-NEXT: sources of n1: item 10; by work.p.one[work.p.bits return std.standard.bit]
-- CHECK-NEXT: 0: '1', '1' to 0, '0' to 1
-- CHECK-NEXT: 1: '0'
-- CHECK-NEXT: sources of n3: item 11, item 12, item 13; by work.p.one[work.p.bits return std.standard.bit]
-- CHECK-NEXT: 0: '1', '1' to 0, '0' to 1
-- CHECK-NEXT: 1: '0', '0' '1' to 1
-- CHECK-NEXT: sources of t2: item 14, item 15; by work.p.three[work.p.bits return std.standard.bit]
-- CHECK-NEXT: 0: '0', '0' '1' to 0
-- CHECK-NEXT: sources of t3: item 16, item 17, item 18; refused
-- CHECK-NEXT: signal t3: refused (resolution) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.three[work.p.bits return std.standard.bit], which depends on the order of its sources, which the text leaves open (LRM 4.6, 14.7.3.2)
-- FILE: t.vhd
package p is
  type bits is array (natural range <>) of bit;
  function four(s : bits) return bit;
  function odd(s : bits) return bit;
  function one(s : bits) return bit;
  function three(s : bits) return bit;
end package;
package body p is
  -- An or, and '1' for four or more.
  function four(s : bits) return bit is
    variable r : bit := '0';
  begin
    for i in s'range loop r := r or s(i); end loop;
    if 4 - s'length < 1 then return '1'; end if;
    return r;
  end function;
  function odd(s : bits) return bit is
    variable r : bit := '0';
  begin
    for i in s'range loop r := r or s(i); end loop;
    if s'length mod 2 = 1 then return not r; end if;
    return r;
  end function;
  -- A single one as it is, an and of more.
  function one(s : bits) return bit is begin
    if 2 - s'length = 1 then return s(s'low); end if;
    for i in s'range loop if s(i) = '0' then return '0'; end if; end loop;
    return '1';
  end function;
  -- With three it is the first after a '1' that it returns.
  function three(s : bits) return bit is
    variable r : bit := '0';
  begin
    for i in s'range loop
      if r = '1' then r := '1'; elsif 3 - s'length = 0 then return s(i); end if;
    end loop;
    return '0';
  end function;
end package body;
use work.p.all;
entity top is port (a, b, c, d : in bit); end entity;
architecture rtl of top is
  signal f3, f4 : four bit;
  signal o3 : odd bit;
  signal n1, n3 : one bit;
  signal t2, t3 : three bit;
begin
  f3 <= a; f3 <= b; f3 <= c;
  f4 <= a; f4 <= b; f4 <= c; f4 <= d;
  o3 <= a; o3 <= b; o3 <= c;
  n1 <= a;
  n3 <= a; n3 <= b; n3 <= c;
  t2 <= a; t2 <= b;
  t3 <= a; t3 <= b; t3 <= c;
end architecture;
