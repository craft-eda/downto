library ieee;
use ieee.std_logic_1164.all;

entity parity_tree is
  generic (WIDTH : positive := 8);
  port (
    data   : in  std_ulogic_vector(WIDTH - 1 downto 0);
    parity : out std_ulogic;
    top    : out std_ulogic
  );
end entity parity_tree;

architecture rtl of parity_tree is
  signal partial : std_ulogic_vector(WIDTH downto 0);
begin
  partial(0) <= '0';
  chain : for i in 0 to WIDTH - 1 generate
    partial(i + 1) <= partial(i) xor data(i);
  end generate chain;
  parity <= partial(WIDTH);
  top    <= data(i);
end architecture rtl;
