library ieee;
use ieee.std_logic_1164.all;
use work.constraint_pkg.all;

-- Four-phase request/acknowledge crossing carrying a data word.
entity handshake_cdc is
  generic (
    WIDTH      : positive := 16;
    MTBF_YEARS : real     := 1.0e5;
    DST_MHZ    : real     := 250.0
  );
  port (
    src_clk, src_rst : in  std_ulogic;
    src_valid        : in  std_ulogic;
    src_data         : in  std_ulogic_vector(WIDTH - 1 downto 0);
    src_ready        : out std_ulogic;
    dst_clk, dst_rst : in  std_ulogic;
    dst_valid        : out std_ulogic;
    dst_data         : out std_ulogic_vector(WIDTH - 1 downto 0)
  );

  group data_path : path (src_data, dst_data);
  attribute multicycle of data_path : group is 2;
end entity handshake_cdc;

architecture rtl of handshake_cdc is
  constant DEPTH : positive := sync_depth(MTBF_YEARS, DST_MHZ);

  signal req, ack       : std_ulogic := '0';
  signal req_sync       : std_ulogic_vector(DEPTH - 1 downto 0) := (others => '0');
  signal ack_sync       : std_ulogic_vector(DEPTH - 1 downto 0) := (others => '0');
  signal held           : std_ulogic_vector(WIDTH - 1 downto 0);
  signal req_seen       : std_ulogic := '0';

  group req_crossing : crossing (req, req_sync);
  group ack_crossing : crossing (ack, ack_sync);
  group held_to_dst : path (held, dst_data);
  group src_side : domain (src_clk, src_proc);
  group dst_side : domain (dst_clk, dst_proc);

  attribute false_path of req_crossing : group is true;
  attribute false_path of ack_crossing : group is true;
  attribute max_skew of held_to_dst : group is 1 ns;
  attribute domain_name of src_side : group is "src";
  attribute domain_name of dst_side : group is "dst";
begin
  src_proc : process (src_clk) is
  begin
    if rising_edge(src_clk) then
      ack_sync <= ack_sync(DEPTH - 2 downto 0) & ack;
      if src_rst = '1' then
        req <= '0';
      elsif req = '0' and ack_sync(DEPTH - 1) = '0' and src_valid = '1' then
        held <= src_data;
        req  <= '1';
      elsif req = '1' and ack_sync(DEPTH - 1) = '1' then
        req <= '0';
      end if;
    end if;
  end process src_proc;

  src_ready <= not req and not ack_sync(DEPTH - 1);

  dst_proc : process (dst_clk) is
  begin
    if rising_edge(dst_clk) then
      req_sync  <= req_sync(DEPTH - 2 downto 0) & req;
      req_seen  <= req_sync(DEPTH - 1);
      dst_valid <= '0';
      if dst_rst = '1' then
        ack <= '0';
      elsif req_sync(DEPTH - 1) = '1' and req_seen = '0' then
        dst_data  <= held;
        dst_valid <= '1';
        ack       <= '1';
      elsif req_sync(DEPTH - 1) = '0' then
        ack <= '0';
      end if;
    end if;
  end process dst_proc;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;

entity handshake_cdc_tb is
  generic (MTBF_DECADES : natural := 5);
end entity handshake_cdc_tb;

architecture sim of handshake_cdc_tb is
  signal src_clk, dst_clk : std_ulogic := '0';
  signal rst              : std_ulogic := '1';
  signal src_valid        : std_ulogic := '0';
  signal src_ready        : std_ulogic;
  signal dst_valid        : std_ulogic;
  signal src_data         : std_ulogic_vector(15 downto 0) := (others => '0');
  signal dst_data         : std_ulogic_vector(15 downto 0);
begin
  src_clk <= not src_clk after 5 ns;
  dst_clk <= not dst_clk after 2 ns;

  dut : entity work.handshake_cdc
    generic map (MTBF_YEARS => 10.0 ** MTBF_DECADES)
    port map (src_clk, rst, src_valid, src_data, src_ready, dst_clk, rst, dst_valid, dst_data);

  process is
    variable received : natural := 0;
  begin
    wait for 20 ns;
    rst <= '0';
    for word in 1 to 4 loop
      wait until rising_edge(src_clk) and src_ready = '1';
      src_data  <= std_ulogic_vector(to_unsigned(word * 1111, 16));
      src_valid <= '1';
      wait until rising_edge(src_clk);
      src_valid <= '0';
      wait until rising_edge(dst_clk) and dst_valid = '1';
      assert to_integer(unsigned(dst_data)) = word * 1111 report "word lost" severity error;
    end loop;
    finish;
  end process;
end architecture sim;
