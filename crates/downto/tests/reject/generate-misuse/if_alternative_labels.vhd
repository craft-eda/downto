library ieee;
use ieee.std_logic_1164.all;

entity output_stage is
  generic (REGISTERED : boolean := true; INVERT : boolean := false);
  port (
    clk  : in  std_ulogic;
    d    : in  std_ulogic_vector(7 downto 0);
    q    : out std_ulogic_vector(7 downto 0)
  );
end entity output_stage;

architecture rtl of output_stage is
begin
  style : if reg_alt : REGISTERED generate
    process (clk) is
    begin
      if rising_edge(clk) then
        q <= d;
      end if;
    end process;
  elsif reg_alt : INVERT generate
    q <= not d;
  else pass_alt : generate
    q <= d;
  end generate style;
end architecture rtl;
