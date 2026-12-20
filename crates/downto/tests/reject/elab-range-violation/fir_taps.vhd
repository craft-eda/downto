library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity fir_bank is
  generic (STAGES : positive := 4);
  port (
    clk  : in  std_ulogic;
    x    : in  signed(11 downto 0);
    y    : out signed(23 downto 0)
  );
end entity fir_bank;

architecture rtl of fir_bank is
  type coef_array is array (natural range <>) of integer range -2048 to 2047;
  constant COEFS : coef_array(0 to STAGES - 1) := (others => 512);
  type tap_array is array (0 to STAGES) of signed(23 downto 0);
  signal taps  : tap_array := (others => (others => '0'));
  signal delay : signed(11 downto 0) := (others => '0');
begin
  taps(0) <= (others => '0');

  stage : for i in 0 to STAGES - 1 generate
    constant COEF : integer := COEFS(i + 1);
  begin
    mac : process (clk) is
    begin
      if rising_edge(clk) then
        taps(i + 1) <= taps(i) + x * to_signed(COEF, 12);
      end if;
    end process mac;
  end generate stage;

  hold : process (clk) is
  begin
    if rising_edge(clk) then
      delay <= x;
    end if;
  end process hold;
  y <= taps(STAGES);
end architecture rtl;
