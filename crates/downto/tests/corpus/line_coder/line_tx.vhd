library ieee;
use ieee.std_logic_1164.all;
use work.line_pkg.all;

entity line_tx is
  generic (CODE : line_code := MANCHESTER; LANES : positive := 2);
  port (
    clk, rst : in  std_ulogic;
    data     : in  std_ulogic_vector(LANES - 1 downto 0);
    tx       : out std_ulogic_vector(2 * LANES - 1 downto 0)
  );
end entity line_tx;

architecture rtl of line_tx is
  component encoder is
    port (clk, rst, bit_in : in std_ulogic; tx : out std_ulogic_vector(1 downto 0));
  end component encoder;
  constant SPB : positive := symbols_per_bit(CODE);
begin
  lane : for i in 0 to LANES - 1 generate
    coder : case CODE generate
      when plain : NRZ =>
        u_enc : component encoder port map (clk, rst, data(i), tx(2 * i + 1 downto 2 * i));
      when inverted : NRZI =>
        u_enc : component encoder port map (clk, rst, data(i), tx(2 * i + 1 downto 2 * i));
      when split : MANCHESTER =>
        u_enc : component encoder port map (clk, rst, data(i), tx(2 * i + 1 downto 2 * i));
      when bipolar : others =>
        u_enc : component encoder port map (clk, rst, data(i), tx(2 * i + 1 downto 2 * i));
    end generate coder;
  end generate lane;

  assert SPB <= 2 report "line code needs more than two symbols" severity failure;
end architecture rtl;

configuration line_tx_cfg of line_tx is
  for rtl
    for lane
      for coder(plain)
        for u_enc : encoder
          use entity work.level_enc(nrz);
        end for;
      end for;
      for coder(inverted)
        for u_enc : encoder
          use entity work.level_enc(nrzi);
        end for;
      end for;
      for coder(split)
        for u_enc : encoder
          use entity work.manchester_enc(rtl) generic map (IEEE_802_3 => false);
        end for;
      end for;
      for coder(bipolar)
        for u_enc : encoder
          use entity work.ami_enc(rtl);
        end for;
      end for;
    end for;
  end for;
end configuration line_tx_cfg;

library ieee;
use ieee.std_logic_1164.all;
use std.env.finish;
use work.line_pkg.all;

entity line_tx_tb is
  generic (CODE : line_code := MANCHESTER);
end entity line_tx_tb;

architecture sim of line_tx_tb is
  signal clk  : std_ulogic := '0';
  signal rst  : std_ulogic := '1';
  signal data : std_ulogic_vector(1 downto 0) := "10";
  signal tx   : std_ulogic_vector(3 downto 0);
begin
  clk <= not clk after 5 ns;

  dut : configuration work.line_tx_cfg
    generic map (CODE => CODE, LANES => 2)
    port map (clk => clk, rst => rst, data => data, tx => tx);

  process is
  begin
    wait until rising_edge(clk);
    rst <= '0';
    wait until rising_edge(clk);
    wait until falling_edge(clk);
    if CODE = MANCHESTER then
      assert tx = "1001" report "manchester symbols" severity error;
    end if;
    assert not is_x(tx) report "unbound encoder" severity error;
    finish;
  end process;
end architecture sim;
