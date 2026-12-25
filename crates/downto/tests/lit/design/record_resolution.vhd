-- A resolution indication of a record names elements; an element it does not
-- name resolves as its own subtype does (DS-4, LRM 6.3, 6.4.2.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK:   type [[RR:[0-9]+]]: rr = work.kinds.rec record (a : type {{[0-9]+}}; b : type {{[0-9]+}}; c : type {{[0-9]+}})
-- CHECK-NEXT:   port link : inout type [[RR]], fields (resolved by work.kinds.wired[std.standard.bit_vector return std.standard.bit]; resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic]; unresolved) at
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package kinds is
  function wired (drivers : bit_vector) return bit;
  type rec is record
    a : bit;
    b : std_logic;
    c : bit;
  end record;
  subtype rr is (a wired) rec;
end package;
package body kinds is
  function wired (drivers : bit_vector) return bit is
  begin
    return or drivers;
  end function;
end package body;
entity top is
  port (
    link : inout work.kinds.rr);
end entity;
architecture rtl of top is
begin
end architecture;
