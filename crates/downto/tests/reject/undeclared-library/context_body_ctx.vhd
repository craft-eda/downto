context sizing_ctx is
  library ieee;
  use ieee.std_logic_1164.all;
  use util.math_pkg.all;
end context sizing_ctx;

context work.sizing_ctx;

entity onehot_encoder is
  generic (WAYS : positive := 8);
  port (
    onehot : in  std_ulogic_vector(WAYS - 1 downto 0);
    index  : out natural range 0 to WAYS - 1;
    valid  : out std_ulogic
  );
end entity onehot_encoder;

architecture rtl of onehot_encoder is
  constant INDEX_BITS : natural := clog2(WAYS);
begin
  assert INDEX_BITS <= 16 severity failure;
  encode : process (all) is
  begin
    index <= 0;
    valid <= '0';
    for i in onehot'range loop
      if onehot(i) = '1' then
        index <= i;
        valid <= '1';
      end if;
    end loop;
  end process encode;
end architecture rtl;
