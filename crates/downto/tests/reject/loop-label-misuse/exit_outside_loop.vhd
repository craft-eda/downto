library ieee;
use ieee.std_logic_1164.all;

entity cmd_decoder is
  port (
    clk   : in  std_ulogic;
    valid : in  std_ulogic;
    cmd   : in  std_ulogic_vector(3 downto 0);
    start : out std_ulogic;
    stop  : out std_ulogic;
    err   : out std_ulogic
  );
end entity cmd_decoder;

architecture rtl of cmd_decoder is
begin
  decode : process (clk) is
  begin
    if rising_edge(clk) then
      start <= '0';
      stop  <= '0';
      err   <= '0';
      if valid = '0' then
        exit;
      end if;
      case cmd is
        when "0001" => start <= '1';
        when "0010" => stop  <= '1';
        when others => err   <= '1';
      end case;
    end if;
  end process decode;
end architecture rtl;
