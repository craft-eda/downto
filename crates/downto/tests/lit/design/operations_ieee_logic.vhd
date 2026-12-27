-- The logical and shift operators, conversions and edge functions of the
-- logic types are subprograms of STD_LOGIC_1164, named by their declaration
-- with its signature, and have no callee. An alias is what it names, and a
-- condition of a logic type has the operator ?? of the package (DS-11, LRM
-- 6.6.3, 9.2.9, 16.7).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: s1 <= ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, b) : type {{[0-9]+}}
-- CHECK: s2 <= ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic](v) : type {{[0-9]+}}
-- CHECK: s3 <= ieee.std_logic_1164."or"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, b) : type {{[0-9]+}}
-- CHECK: v1 <= ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector](v, w) as type {{[0-9]+}}
-- CHECK: v2 <= ieee.std_logic_1164."xor"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector](a, w) as type {{[0-9]+}}
-- CHECK: v3 <= ieee.std_logic_1164."sll"[ieee.std_logic_1164.std_ulogic_vector, std.standard.integer return ieee.std_logic_1164.std_ulogic_vector](v, 1) as type {{[0-9]+}}
-- CHECK: v4 <= ieee.std_logic_1164.to_x01[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector](v) as type {{[0-9]+}}
-- CHECK: t1 <= ieee.std_logic_1164.is_x[ieee.std_logic_1164.std_ulogic_vector return std.standard.boolean](v) : type {{[0-9]+}}
-- CHECK: if ieee.std_logic_1164."??"[ieee.std_logic_1164.std_ulogic return std.standard.boolean](b) : type {{[0-9]+}}
-- CHECK: s4 <= ieee.std_logic_1164.to_stdulogic[std.standard.bit return ieee.std_logic_1164.std_ulogic](x) : type {{[0-9]+}}
-- CHECK: if ieee.std_logic_1164.rising_edge[ieee.std_logic_1164.std_ulogic return std.standard.boolean](clk) : type {{[0-9]+}}
-- CHECK: report ieee.std_logic_1164.to_hstring[ieee.std_logic_1164.std_ulogic_vector return std.standard.string](v) : type {{[0-9]+}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package names is
  alias edge is rising_edge[std_ulogic return boolean];
  alias "+" is "or"[std_ulogic, std_ulogic return std_ulogic];
end package;
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (clk, a, b : in std_logic; v, w : in std_logic_vector(3 downto 0); x : in bit);
end entity;
architecture rtl of top is
  use work.names.all;
  signal s1, s2, s3, s4 : std_logic;
  signal v1, v2, v3, v4 : std_logic_vector(3 downto 0);
  signal t1 : boolean;
begin
  s1 <= a and b;
  s2 <= and v;
  s3 <= a + b;
  v1 <= v and w;
  v2 <= a xor w;
  v3 <= v sll 1;
  v4 <= to_x01(v);
  t1 <= is_x(v);
  s4 <= to_stdulogic(x) when b;
  process (clk)
  begin
    if edge(clk) then
      report to_hstring(v);
    end if;
  end process;
end architecture;
