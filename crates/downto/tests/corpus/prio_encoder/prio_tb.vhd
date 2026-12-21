library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.prio_pkg.all;

entity prio_tb is
  generic (WIDTH : positive := 7);
end entity prio_tb;

architecture sim of prio_tb is
  constant IW : positive := index_width(WIDTH);
  constant EXHAUSTIVE : boolean := WIDTH <= 10;

  signal req : std_ulogic_vector(WIDTH - 1 downto 0) := (others => '0');
  signal tree_valid, flat_valid, leaf_valid : std_ulogic;
  signal tree_index, flat_index : unsigned(IW - 1 downto 0);
  signal tree_grant, flat_grant : std_ulogic_vector(WIDTH - 1 downto 0);
  signal leaf_req   : std_ulogic_vector(3 downto 0);
  signal leaf_index : unsigned(1 downto 0);
begin
  tree_dut : entity work.prio_enc(tree)
    generic map (WIDTH => WIDTH)
    port map (req => req, valid => tree_valid, index => tree_index, grant => tree_grant);

  flat_dut : configuration work.prio_enc_flat
    generic map (WIDTH => WIDTH)
    port map (req => req, valid => flat_valid, index => flat_index, grant => flat_grant);

  leaf_req <= std_ulogic_vector(resize(unsigned(req), 4));

  leaf_dut : entity work.prio4
    port map (req => leaf_req, valid => leaf_valid, index => leaf_index);

  check : process is
    variable expected : integer;
    variable pattern  : unsigned(WIDTH - 1 downto 0) := (others => '0');
    variable count    : natural := 0;
  begin
    loop
      req <= std_ulogic_vector(pattern);
      wait for 1 ns;
      expected := lowest_set(req);
      assert ?? (tree_valid ?= flat_valid) report "valid differs" severity error;
      assert (tree_valid = '1') = (expected >= 0) report "valid wrong" severity error;
      if expected >= 0 then
        assert to_integer(tree_index) = expected and tree_index = flat_index
          report "index for " & to_string(req) & " is " & integer'image(to_integer(tree_index))
          severity error;
        assert tree_grant = flat_grant and tree_grant(expected) = '1' and xor tree_grant = '1'
          report "grant not one-hot" severity error;
      end if;
      if expected >= 0 and expected < 4 then
        assert leaf_valid = '1' and leaf_index = expected severity error;
      end if;
      count := count + 1;
      exit when EXHAUSTIVE and pattern = (pattern'range => '1');
      exit when not EXHAUSTIVE and count = 4096;
      if EXHAUSTIVE then
        pattern := pattern + 1;
      else
        pattern := pattern(pattern'high - 1 downto 0) & (pattern(pattern'high) xnor pattern(pattern'high - 2));
      end if;
    end loop;
    report "checked " & integer'image(count) & " request patterns";
    report "prio_encoder: PASS";
    std.env.finish;
  end process check;
end architecture sim;
