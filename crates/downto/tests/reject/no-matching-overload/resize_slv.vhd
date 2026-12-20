library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity sign_extend is
  generic (
    IN_BITS  : positive := 12;
    OUT_BITS : positive := 16
  );
  port (
    clk  : in  std_ulogic;
    din  : in  std_ulogic_vector(IN_BITS - 1 downto 0);
    dout : out std_ulogic_vector(OUT_BITS - 1 downto 0)
  );
end entity sign_extend;

architecture rtl of sign_extend is
begin
  assert OUT_BITS >= IN_BITS severity failure;

  widen : process (clk) is
  begin
    if rising_edge(clk) then
      dout <= resize(din, OUT_BITS);
    end if;
  end process widen;
end architecture rtl;
