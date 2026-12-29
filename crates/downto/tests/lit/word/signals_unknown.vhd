-- What the design does not know can be another source of each signal, and the
-- table says so. A function of the user is refused then, as the number of its
-- values is not known, and RESOLVED is not (WS-10, DS-12).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 0: the value of constant k: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant k is not evaluated (call) (in work.top(rtl))
-- CHECK: sources of a: unknown; unresolved
-- CHECK-NEXT: sources of c: unknown; resolved
-- CHECK-NEXT: sources of q: item 1, unknown; resolved
-- CHECK-NEXT: sources of n: process 3, unknown; unresolved
-- CHECK-NEXT: sources of s: item 0, unknown; refused
-- CHECK-NEXT: sources of u: item 2, unknown; unresolved
-- CHECK-NEXT: sources of v: item 3, unknown; unresolved
-- CHECK-NEXT: signal s: refused (unknown) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.wired[work.p.wires return std.standard.bit], and something the design does not know can be a source
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package p is
  type wires is array (natural range <>) of bit;
  function wired(s : wires) return bit;
  function f(x : integer) return integer;
  attribute foreign of f : function is "lib f";
end package;
package body p is
  function wired(s : wires) return bit is begin
    for i in s'range loop if s(i) = '1' then return '1'; end if; end loop;
    return '0';
  end function;
  function f(x : integer) return integer is begin
    return x;
  end function;
end package body;
library ieee;
use ieee.std_logic_1164.all;
use work.p.all;
entity top is port (a : in bit; c : in std_logic; q : out std_logic; n : out integer); end entity;
architecture rtl of top is
  signal s : wired bit;
  signal u, v : bit;
  constant k : integer := f(1);
begin
  s <= a;
  q <= c;
  u <= a;
  n <= k;
  -- Nothing can be a source of the implicit signal GUARD.
  b : block (a = '1') is begin
    v <= guarded a;
  end block;
end architecture;
