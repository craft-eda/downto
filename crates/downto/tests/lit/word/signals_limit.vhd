-- The search for the results of a resolution function has the steps of one
-- process: a call and each operation that it executes count (WS-15).
-- RUN: downto word --max-steps 700 --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: sources of s: item 0, item 1; by work.p.wired[work.p.wires return std.standard.bit]
-- CHECK-NEXT: 0: '0', '0' to 0, '1' to 1
-- CHECK-NEXT: 1: '1', '0' '1' to 1
-- CHECK-NEXT: sources of t: item 2, item 3; refused
-- CHECK-NEXT: signal t: refused (limit) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.slow[work.p.wires return std.standard.bit], and to try it for every choice of values takes more than 700 steps
-- FILE: t.vhd
package p is
  type wires is array (natural range <>) of bit;
  function wired(s : wires) return bit;
  function slow(s : wires) return bit;
end package;
package body p is
  function wired(s : wires) return bit is begin
    for i in s'range loop if s(i) = '1' then return '1'; end if; end loop;
    return '0';
  end function;
  function slow(s : wires) return bit is
    variable n : natural := 0;
  begin
    while n < 50 loop n := n + 1; end loop;
    for i in s'range loop if s(i) = '1' then return '1'; end if; end loop;
    return '0';
  end function;
end package body;
use work.p.all;
entity top is port (a, b : in bit); end entity;
architecture rtl of top is
  signal s : wired bit;
  signal t : slow bit;
begin
  s <= a; s <= b;
  t <= a; t <= b;
end architecture;
