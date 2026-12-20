library ieee;
use ieee.std_logic_1164.all;

entity mux2 is
  generic (WIDTH : positive := 8);
  port (
    sel  : in  std_ulogic;
    a, b : in  std_ulogic_vector(WIDTH - 1 downto 0);
    y    : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity mux2;

architecture rtl of mux2 is
begin
  y <= b when sel = '1' else a;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity bypass_path is
  port (
    bypass   : in  std_ulogic;
    pipe_out : in  std_ulogic_vector(15 downto 0);
    raw_in   : in  std_ulogic_vector(15 downto 0);
    result   : out std_ulogic_vector(15 downto 0)
  );
end entity bypass_path;

architecture rtl of bypass_path is
begin
  sel : entity work.mux2
    generic map (WIDTH => 16)
    port map (sel => bypass, a => pipe_out, a => raw_in, y => result);
end architecture rtl;
