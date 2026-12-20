library ieee;
use ieee.std_logic_1164.all;

entity hash_table_probe is
  generic (
    BUCKETS : positive := 16;
    function hash(key : natural) return natural
  );
  port (
    clk    : in  std_ulogic;
    lookup : in  std_ulogic;
    key    : in  natural;
    bucket : out natural range 0 to BUCKETS - 1
  );
end entity hash_table_probe;

architecture rtl of hash_table_probe is
begin
  probe : process (clk) is
  begin
    if rising_edge(clk) and lookup = '1' then
      bucket <= hash(key) mod BUCKETS;
    end if;
  end process probe;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity flow_cache is
  port (clk, lookup : in std_ulogic; flow_id : in natural; slot : out natural range 0 to 63);
end entity flow_cache;

architecture rtl of flow_cache is
  function fold(key : natural) return natural is
  begin
    return key / 64 + key mod 64;
  end function;
begin
  probe : entity work.hash_table_probe
    generic map (BUCKETS => 64)
    port map (clk => clk, lookup => lookup, key => flow_id, bucket => slot);
end architecture rtl;
