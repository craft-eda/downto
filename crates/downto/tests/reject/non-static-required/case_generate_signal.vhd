library ieee;
use ieee.std_logic_1164.all;

entity crc_engine is
  generic (POLY_SEL : natural range 0 to 1 := 0);
  port (
    clk     : in  std_ulogic;
    variant : in  natural range 0 to 1;
    d       : in  std_ulogic;
    crc     : out std_ulogic_vector(15 downto 0)
  );
end entity crc_engine;

architecture rtl of crc_engine is
  signal state : std_ulogic_vector(15 downto 0) := (others => '1');
  signal fb    : std_ulogic;
begin
  fb <= d xor state(15);
  poly : case variant generate
    when ccitt : 0 =>
      state <= (state(14 downto 0) & '0') xor (x"1021" and (15 downto 0 => fb)) when rising_edge(clk);
    when ibm : 1 =>
      state <= (state(14 downto 0) & '0') xor (x"8005" and (15 downto 0 => fb)) when rising_edge(clk);
  end generate poly;
  crc <= state;
end architecture rtl;
