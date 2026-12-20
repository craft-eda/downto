library ieee;
use ieee.std_logic_1164.all;

entity bank_select is
  port (
    addr_hi : in  std_ulogic_vector(1 downto 0);
    cs_rom  : out std_ulogic;
    cs_ram  : out std_ulogic;
    cs_io   : out std_ulogic;
    cs_ext  : out std_ulogic
  );
end entity bank_select;

architecture rtl of bank_select is
begin
  decode : process (all) is
  begin
    cs_rom <= '0';
    cs_ram <= '0';
    cs_io  <= '0';
    cs_ext <= '0';
    case addr_hi is
      when "00" => cs_rom <= '1';
      when "01" => cs_ram <= '1';
      when "10" => cs_io  <= '1';
      when "11" => cs_ext <= '1';
    end case;
  end process decode;
end architecture rtl;
