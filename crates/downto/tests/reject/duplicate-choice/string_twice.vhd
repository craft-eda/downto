library ieee;
use ieee.std_logic_1164.all;

entity irq_vector is
  port (
    pending : in  std_ulogic_vector(2 downto 0);
    vector  : out std_ulogic_vector(7 downto 0)
  );
end entity irq_vector;

architecture rtl of irq_vector is
begin
  encode : process (pending) is
  begin
    case pending is
      when "001"  => vector <= x"10";
      when "010"  => vector <= x"14";
      when "011"  => vector <= x"10";
      when "100"  => vector <= x"18";
      when "101"  => vector <= x"10";
      when "110"  => vector <= x"14";
      when "010"  => vector <= x"10";
      when others => vector <= x"00";
    end case;
  end process encode;
end architecture rtl;
