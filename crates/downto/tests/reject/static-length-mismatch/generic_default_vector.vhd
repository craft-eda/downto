library ieee;
use ieee.std_logic_1164.all;

entity id_register is
  generic (
    VENDOR  : std_ulogic_vector(11 downto 0) := x"5A3";
    PART    : std_ulogic_vector(15 downto 0) := x"C0DE";
    VERSION : std_ulogic_vector(3 downto 0)  := x"12"
  );
  port (
    sel  : in  natural range 0 to 2;
    data : out std_ulogic_vector(15 downto 0)
  );
end entity id_register;

architecture rtl of id_register is
begin
  with sel select
    data <= "0000" & VENDOR      when 0,
            PART                 when 1,
            x"000" & VERSION     when others;
end architecture rtl;
