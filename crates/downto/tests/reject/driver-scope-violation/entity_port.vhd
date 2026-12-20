library ieee;
use ieee.std_logic_1164.all;

entity cmd_decoder is
  port (
    clk    : in  std_ulogic;
    cmd    : in  std_ulogic_vector(3 downto 0);
    ack    : out std_ulogic;
    nak    : out std_ulogic
  );

  procedure acknowledge(signal target : out std_ulogic) is
  begin
    ack <= '1';
  end procedure;
end entity cmd_decoder;

architecture rtl of cmd_decoder is
begin
  decode : process (clk) is
  begin
    if rising_edge(clk) then
      ack    <= '0';
      nak    <= '0';
      case cmd is
        when "0001" | "0010" => acknowledge(ack);
        when others => acknowledge(nak);
      end case;
    end if;
  end process decode;
end architecture rtl;
