-- The JSON form of the table of signals: the sources, how they are resolved,
-- and the table of a function of the user (WS-10, WS-13).
-- RUN: downto word --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: "signals":[{"signal":{"object":3},"sources":[{"item":0},{"item":1}],"forced":{"driving":false,"effective":false},"resolution":{"function":{"function":3,"values":[0,1],"merges":[{"value":0,"next":[0,1]},{"value":1,"next":[1,1]}]}}}
-- CHECK-SAME: ,{"signal":{"object":4},"sources":[{"item":2},{"item":3}],"forced":{"driving":false,"effective":false},"resolution":{"refused":1}}
-- CHECK-SAME: ,{"signal":{"object":5},"sources":[{"item":4},{"item":5}],"forced":{"driving":false,"effective":false},"resolution":{"elements":{"function":{"function":3,"values":[0,1],"merges":[{"value":0,"next":[0,1]},{"value":1,"next":[1,1]}]}}}}
-- CHECK-SAME: ,{"signal":{"object":6},"sources":[{"process":6}],"forced":{"driving":false,"effective":true},"resolution":"unresolved"}]
-- FILE: t.vhd
package p is
  type wires is array (natural range <>) of bit;
  function wired(s : wires) return bit;
  function last(s : wires) return bit;
end package;
package body p is
  function wired(s : wires) return bit is begin
    for i in s'range loop if s(i) = '1' then return '1'; end if; end loop;
    return '0';
  end function;
  function last(s : wires) return bit is begin
    return s(s'right);
  end function;
end package body;
use work.p.all;
entity top is port (a, b : in bit; c : in boolean); end entity;
architecture rtl of top is
  signal s : wired bit;
  signal t : last bit;
  signal v : (wired) wires(0 to 1);
  signal u : bit;
begin
  s <= a;
  s <= b;
  t <= a;
  t <= b;
  v <= (a, b);
  v(0) <= b;
  process (all) begin
    if c then u <= force a; end if;
  end process;
end architecture;
