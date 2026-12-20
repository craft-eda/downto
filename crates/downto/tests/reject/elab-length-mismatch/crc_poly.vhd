library ieee;
use ieee.std_logic_1164.all;

entity crc_unit is
  generic (
    WIDTH : positive := 16;
    POLY  : std_ulogic_vector
  );
  port (
    clk   : in  std_ulogic;
    clear : in  std_ulogic;
    din   : in  std_ulogic;
    crc   : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity crc_unit;

architecture rtl of crc_unit is
  constant P : std_ulogic_vector(WIDTH - 1 downto 0) := POLY;
  signal reg : std_ulogic_vector(WIDTH - 1 downto 0) := (others => '1');
begin
  shift : process (clk) is
    variable fb : std_ulogic;
  begin
    if rising_edge(clk) then
      if clear = '1' then
        reg <= (others => '1');
      else
        fb  := reg(WIDTH - 1) xor din;
        reg <= (reg(WIDTH - 2 downto 0) & '0') xor (P and (P'range => fb));
      end if;
    end if;
  end process shift;
  crc <= reg;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity hdlc_fcs is
  port (clk, clear, bit_in : in std_ulogic; fcs : out std_ulogic_vector(15 downto 0));
end entity hdlc_fcs;

architecture rtl of hdlc_fcs is
begin
  u : entity work.crc_unit
    generic map (WIDTH => 16, POLY => x"04C11DB7")
    port map (clk => clk, clear => clear, din => bit_in, crc => fcs);
end architecture rtl;
