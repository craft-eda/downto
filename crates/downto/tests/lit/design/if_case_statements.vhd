-- If and case statements: the branches in order, a condition with the
-- condition operator applied to it, and each choice with its value or range
-- (DS-9, DS-11, LRM 9.2.9, 10.8, 10.9). `case?` keeps the matching relation.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process p in block 0: process on a, n, s, v(0), v at
-- CHECK-NEXT: if (?? a) : type 7
-- CHECK-NEXT: q <= 1
-- CHECK-NEXT: outer: if (n = 1) : type 7
-- CHECK-NEXT: q <= 2
-- CHECK-NEXT: elsif (s = run) : type 7
-- CHECK-NEXT: q <= 3
-- CHECK-NEXT: if (v(0) = '1') : type 7
-- CHECK-NEXT: q <= 4
-- CHECK-NEXT: else
-- CHECK-NEXT: null
-- CHECK-NEXT: else
-- CHECK-NEXT: q <= 5
-- CHECK-NEXT: choose: case s
-- CHECK-NEXT: when idle
-- CHECK-NEXT: q <= 6
-- CHECK-NEXT: when load to run
-- CHECK-NEXT: q <= 7
-- CHECK-NEXT: when stop
-- CHECK-NEXT: null
-- CHECK-NEXT: case n
-- CHECK-NEXT: when 0 | 4
-- CHECK-NEXT: q <= 8
-- CHECK-NEXT: when 5 to 7
-- CHECK-NEXT: q <= 9
-- CHECK-NEXT: when 15 downto 13
-- CHECK-NEXT: q <= 10
-- CHECK-NEXT: when others
-- CHECK-NEXT: case v
-- CHECK-NEXT: when "000" (0 to 2)
-- CHECK-NEXT: q <= 11
-- CHECK-NEXT: when "001" (0 to 2)
-- CHECK-NEXT: q <= 12
-- CHECK-NEXT: when "010" (0 to 2)
-- CHECK-NEXT: q <= 13
-- CHECK-NEXT: when others
-- CHECK-NEXT: q <= 14
-- CHECK-NEXT: case? v
-- CHECK-NEXT: when "1--" (0 to 2)
-- CHECK-NEXT: q <= 15
-- CHECK-NEXT: when "01-" (0 to 2)
-- CHECK-NEXT: q <= 16
-- CHECK-NEXT: when others
-- CHECK-NEXT: q <= 17
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a : in bit; v : in std_ulogic_vector(2 downto 0); n : in integer range 0 to 15);
end entity;
architecture rtl of top is
  type state is (idle, load, run, stop);
  subtype busy is state range load to run;
  constant two : natural := 2;
  signal s : state;
  signal q : integer;
begin
  p : process (all)
  begin
    if a then
      q <= 1;
    end if;
    outer : if n = 1 then
      q <= 2;
    elsif s = run then
      q <= 3;
      if v(0) = '1' then
        q <= 4;
      else
        null;
      end if;
    else
      q <= 5;
    end if outer;
    choose : case s is
      when idle => q <= 6;
      when busy => q <= 7;
      when stop => null;
    end case choose;
    case n is
      when 0 | 4 => q <= 8;
      when two + 3 to 7 => q <= 9;
      when 15 downto 13 => q <= 10;
      when others =>
    end case;
    case v is
      when "000" => q <= 11;
      when ('0', '0', '1') => q <= 12;
      when "01" & '0' => q <= 13;
      when others => q <= 14;
    end case;
    case? v is
      when "1--" => q <= 15;
      when "01-" => q <= 16;
      when others => q <= 17;
    end case?;
  end process;
end architecture;
