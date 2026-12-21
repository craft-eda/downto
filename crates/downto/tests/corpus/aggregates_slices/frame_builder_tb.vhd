library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.header_pkg.all;

entity frame_builder_tb is
  generic (TAG_BITS : positive := 16);
end entity frame_builder_tb;

architecture sim of frame_builder_tb is
  constant FRAME_BITS : positive := header_bits(TAG_BITS) + 8;
  constant LANES_N    : positive := (FRAME_BITS + 7) / 8;

  subtype tagged_header_t is header_t(tag(TAG_BITS - 1 downto 0));
  type header_list_t is array (natural range <>) of tagged_header_t;

  constant CASES : header_list_t := (
    (version => x"1", kind => data, urgent => '0', length => to_unsigned(64, 12),
     tag => (others => '0')),
    (x"2", ack, '1', x"FFF", '1' & (TAG_BITS - 2 downto 0 => '0')),
    (version => "0011", kind => control, urgent => '1', length => (11 => '1', 3 downto 0 => "1010", others => '0'),
     tag => std_ulogic_vector(to_unsigned(16#5A#, TAG_BITS))));

  signal clk      : std_ulogic := '0';
  signal load     : std_ulogic := '0';
  signal header   : tagged_header_t := CASES(0);
  signal frame    : std_ulogic_vector(FRAME_BITS - 1 downto 0);
  signal lanes    : lane_vector(0 to LANES_N - 1);
  signal out_port : natural range 0 to 3;
  signal stop     : boolean := false;
begin
  clk <= not clk after 5 ns when not stop;

  dut : entity work.frame_builder
    generic map (TAG_BITS => TAG_BITS)
    port map (clk => clk, load => load, header => header, frame => frame,
              lanes => lanes, out_port => out_port);

  check : process is
    variable decoded : tagged_header_t;
    variable sum     : std_ulogic_vector(7 downto 0);
    variable body_v  : std_ulogic_vector(FRAME_BITS - 9 downto 0);
    variable nibbles : unsigned(7 downto 0);
    variable as_int  : integer;
  begin
    for i in CASES'range loop
      header <= CASES(i);
      load <= '1';
      wait until rising_edge(clk);
      load <= '0';
      wait until falling_edge(clk);
      (sum, body_v) := frame;
      decoded := unpack(body_v);
      assert decoded = CASES(i) report "round trip failed for case " & integer'image(i) severity error;
      assert xor body_v = '0' report "parity" severity error;
      nibbles := unsigned'(decoded.version & unsigned(KIND_CODES(decoded.kind)) & decoded.urgent & '1');
      as_int := integer(real(to_integer(nibbles)) * 0.5);
      assert as_int = (to_integer(nibbles) + 1) / 2 severity error;
      assert lanes(LANES_N - 1) = x"00" or FRAME_BITS mod 8 /= 0 severity note;
      assert out_port = ROUTES(2, kind_t'pos(CASES(i).kind)) severity error;
    end loop;
    stop <= true;
    -- The clock stops after its pending edge.
    wait for 10 ns;
    std.env.finish;
  end process check;
end architecture sim;
