-- The text does not state the index range of an array with a single value, which is
-- no concatenation (LRM 9.2.5, 14.7.3.2). A function that does not ask for it has a
-- table. Any other is called with each range of the index subtype, in both
-- directions, and is refused where these are too many (WS-10, WS-15).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: sources of n1: item 0; refused
-- CHECK-NEXT: sources of n2: item 1, item 2; by work.p.low[work.p.bits return std.standard.bit]
-- CHECK-NEXT: 0: nothing, '0' to 1, '1' to 2
-- CHECK-NEXT: 1: nothing, '0' to 3, '1' to 4
-- CHECK-NEXT: 2: nothing, '0' '1' to 4
-- CHECK-NEXT: 3: '0'
-- CHECK-NEXT: 4: '1'
-- CHECK-NEXT: sources of f1: item 3; refused
-- CHECK-NEXT: sources of u1: item 4; refused
-- CHECK-NEXT: sources of o1: item 5; refused
-- CHECK-NEXT: sources of o2: item 6, item 7; by work.p.from_0[work.p.bits return std.standard.bit]
-- CHECK-NEXT: 0: nothing, '0' to 1, '1' to 2
-- CHECK-NEXT: 1: nothing, '0' to 3, '1' to 4
-- CHECK-NEXT: 2: nothing, '0' '1' to 4
-- CHECK-NEXT: 3: '0'
-- CHECK-NEXT: 4: '1'
-- CHECK-NEXT: sources of e1: item 8; by work.p.each[work.p.bits return std.standard.bit]
-- CHECK-NEXT: 0: '0', '0' to 0, '1' to 1
-- CHECK-NEXT: 1: '1'
-- CHECK-NEXT: sources of b1: item 9; by work.p.back[work.p.bits return std.standard.bit]
-- CHECK-NEXT: 0: '0', '0' to 0, '1' to 1
-- CHECK-NEXT: 1: '1'
-- CHECK-NEXT: sources of w1: item 10; by work.p.wide[work.p.list return std.standard.bit]
-- CHECK-NEXT: 0: nothing, '0' to 1, '1' to 2
-- CHECK-NEXT: 1: '0'
-- CHECK-NEXT: 2: '1'
-- CHECK-NEXT: signal n1: refused (limit) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.low[work.p.bits return std.standard.bit], and to try it for every index range of a single source, which the text leaves open (LRM 14.7.3.2), takes more than 1048576 steps
-- CHECK-NEXT: signal f1: refused (resolution) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.low_of_few[work.p.list return std.standard.bit], which depends on the index value of a single source, which the text leaves open (LRM 14.7.3.2)
-- CHECK-NEXT: signal u1: refused (resolution) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.up[work.p.list return std.standard.bit], which depends on the index value of a single source, which the text leaves open (LRM 14.7.3.2)
-- CHECK-NEXT: signal o1: refused (resolution) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.from_0[work.p.bits return std.standard.bit], which has no static result for some of the values that its sources can have
-- FILE: t.vhd
package p is
  type bits is array (natural range <>) of bit;
  type few is range 0 to 3;
  type list is array (few range <>) of bit;
  function low(s : bits) return bit;
  function low_of_few(s : list) return bit;
  function up(s : list) return bit;
  function from_0(s : bits) return bit;
  function each(s : bits) return bit;
  function back(s : bits) return bit;
  function wide(s : list) return bit;
end package;
package body p is
  -- Another value for one of the ranges between the bounds.
  function low(s : bits) return bit is begin
    if s'length = 1 and s'low = 1 then return '1'; end if;
    for i in s'range loop if s(i) = '1' then return '1'; end if; end loop;
    return '0';
  end function;
  function low_of_few(s : list) return bit is begin
    if s'length = 1 and s'low = 1 then return '1'; end if;
    for i in s'range loop if s(i) = '1' then return '1'; end if; end loop;
    return '0';
  end function;
  function up(s : list) return bit is begin
    if s'length = 1 and not s'ascending then return '1'; end if;
    return s(s'left);
  end function;
  function from_0(s : bits) return bit is begin
    for i in 0 to s'length - 1 loop if s(i) = '1' then return '1'; end if; end loop;
    return '0';
  end function;
  function each(s : bits) return bit is begin
    for i in s'low to s'high loop if s(i) = '1' then return '1'; end if; end loop;
    return '0';
  end function;
  function back(s : bits) return bit is begin
    for i in s'high downto s'low loop if s(i) = '1' then return '1'; end if; end loop;
    return '0';
  end function;
  -- It asks, and gives the same for each.
  function wide(s : list) return bit is begin
    if s'low > 0 and s'high < 3 then return s(s'high); end if;
    return s(s'low);
  end function;
end package body;
use work.p.all;
entity top is port (a, b : in bit); end entity;
architecture rtl of top is
  signal n1, n2 : low bit;
  signal f1 : low_of_few bit;
  signal u1 : up bit;
  signal o1, o2 : from_0 bit;
  signal e1 : each bit;
  signal b1 : back bit;
  signal w1 : wide bit;
begin
  n1 <= a;
  n2 <= a; n2 <= b;
  f1 <= a;
  u1 <= a;
  o1 <= a;
  o2 <= a; o2 <= b;
  e1 <= a;
  b1 <= a;
  w1 <= a;
end architecture;
