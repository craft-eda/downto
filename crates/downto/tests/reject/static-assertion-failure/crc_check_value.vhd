library ieee;
use ieee.std_logic_1164.all;

package crc16_pkg is
  constant POLY  : std_ulogic_vector(15 downto 0) := x"1021";
  constant INIT  : std_ulogic_vector(15 downto 0) := x"FFFF";
  constant CHECK : std_ulogic_vector(15 downto 0) := x"29B2";
  function crc_of(text : string) return std_ulogic_vector;
  function self_test return boolean;
end package crc16_pkg;

package body crc16_pkg is
  function crc_of(text : string) return std_ulogic_vector is
    variable crc  : std_ulogic_vector(15 downto 0) := INIT;
    variable byte : natural;
  begin
    for i in text'range loop
      byte := character'pos(text(i));
      for b in 7 downto 0 loop
        if (crc(15) xor std_ulogic'val(2 + (byte / 2 ** b) mod 2)) = '1' then
          crc := (crc(14 downto 0) & '0') xor POLY;
        else
          crc := crc(14 downto 0) & '0';
        end if;
      end loop;
    end loop;
    return crc;
  end function;

  function self_test return boolean is
  begin
    assert crc_of("123456789") = CHECK report "CRC-16 check value mismatch" severity failure;
    return true;
  end function;
end package body crc16_pkg;

library ieee;
use ieee.std_logic_1164.all;
use work.crc16_pkg.all;

entity crc_unit is
  port (clk : in std_ulogic; ok : out boolean);
end entity crc_unit;

architecture rtl of crc_unit is
  constant TESTED : boolean := self_test;
begin
  ok <= TESTED;
end architecture rtl;
