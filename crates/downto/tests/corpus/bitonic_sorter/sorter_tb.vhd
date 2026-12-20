use std.env.finish;
use work.packet_pkg.all;

entity sorter_tb is
  generic (
    LOG2_N : natural := 3;
    TRIALS : positive := 8
  );
end entity sorter_tb;

architecture sim of sorter_tb is
  constant N : positive := 2 ** LOG2_N;

  package int_sort is new work.sort_generic_pkg
    generic map (element_t => integer);
  package packet_sort is new work.sort_generic_pkg
    generic map (element_t => packet, "<" => higher_priority);

  alias int_vector is int_sort.element_vector;

  signal ints_in, ints_out       : integer_vector(0 to N - 1);
  signal reversed               : integer_vector(0 to N - 1);
  signal packets_in, packets_out : packet_vector(0 to N - 1);

  function scramble(seed : natural) return integer_vector is
    variable v     : integer_vector(0 to N - 1);
    variable state : natural := seed;
  begin
    for i in v'range loop
      state := (state * 1103 + 12345) mod 65536;
      v(i)  := state mod 1000 - 500;
    end loop;
    return v;
  end function;
begin
  ints : entity work.bitonic_sort
    generic map (N => N)
    port map (din => ints_in, dout => ints_out);

  descending : entity work.bitonic_sort
    generic map (N => N, UP => false)
    port map (din => ints_in, dout => reversed);

  packets : entity work.packet_network
    generic map (LOG2_N => LOG2_N)
    port map (din => packets_in, dout => packets_out);

  stimulus : process is
    variable raw : integer_vector(0 to N - 1);
  begin
    for trial in 1 to TRIALS loop
      raw := scramble(trial);
      ints_in <= raw;
      for i in raw'range loop
        packets_in(i) <= (priority => abs raw(i) mod 8, tag => i);
      end loop;
      wait for 1 ns;
      assert int_vector(ints_out) = int_sort.sorted(int_vector(raw))
        report "network disagrees with reference sort" severity error;
      assert int_sort.is_sorted(int_vector(ints_out), true) report "integers out of order" severity error;
      assert packet_sort.is_sorted(packet_sort.element_vector(packets_out), true) report "packets out of order" severity error;
      for i in 0 to N - 1 loop
        assert ints_out(i) = reversed(N - 1 - i) severity error;
      end loop;
    end loop;
    finish;
  end process stimulus;
end architecture sim;
