library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.mac_types.all;

-- A row of multiply-accumulate lanes. Lane binding is fixed here; whether a
-- lane saturates is decided later by a configuration (incremental binding).
entity mac_cluster is
  generic (
    LANES : positive := 4;
    WIDTH : positive := 8;
    TAPS  : positive := 16
  );
  port (
    clk      : in  std_ulogic;
    clr      : in  std_ulogic;
    a_in     : in  signed_array(0 to LANES - 1)(WIDTH - 1 downto 0);
    b_in     : in  signed_array(0 to LANES - 1)(WIDTH - 1 downto 0);
    acc_out  : out signed_array;
    overflow : out std_ulogic_vector(0 to LANES - 1)
  );
end entity mac_cluster;

architecture structure of mac_cluster is
  package lane_math is
    function acc_width(operand_bits, depth : positive) return positive;
    function lane_name(i : natural) return string;
  end package lane_math;

  package body lane_math is
    function acc_width(operand_bits, depth : positive) return positive is
      variable guard : natural := 0;
    begin
      while 2 ** guard < depth loop
        guard := guard + 1;
      end loop;
      return 2 * operand_bits + guard;
    end function;

    function lane_name(i : natural) return string is
    begin
      return "lane" & integer'image(i);
    end function;
  end package body lane_math;

  use lane_math.all;

  constant ACC_BITS : positive := acc_width(WIDTH, TAPS);

  component mac_c is
    generic (
      WIDTH    : positive;
      ACC_BITS : positive;
      SATURATE : boolean := false
    );
    port (
      clk      : in  std_ulogic;
      clr      : in  std_ulogic;
      a, b     : in  signed(WIDTH - 1 downto 0);
      acc      : out signed(ACC_BITS - 1 downto 0);
      overflow : out std_ulogic
    );
  end component mac_c;

  group signal_pair is (signal, signal);
  group lane_set is (label <>);
  attribute floorplan : string;
  attribute max_skew  : time;

  group operands : signal_pair (a_in, b_in);
  group datapath : lane_set (lane, watch);

  attribute floorplan of datapath : group is "column_0";
  attribute max_skew of operands : group is 150 ps;
begin
  assert acc_out'length = LANES and acc_out(acc_out'left)'length = ACC_BITS
    report "acc_out must be " & integer'image(LANES) & " lanes of " & integer'image(ACC_BITS) & " bits"
    severity failure;

  lane : for i in 0 to LANES - 1 generate
    for u : mac_c use entity work.mac_unit(rtl);
  begin
    u : component mac_c
      generic map (WIDTH => WIDTH, ACC_BITS => ACC_BITS)
      port map (
        clk => clk, clr => clr, a => a_in(i), b => b_in(i),
        acc => acc_out(acc_out'left + i), overflow => overflow(i)
      );
  end generate lane;

  watch : process (clk) is
    package sticky is
      procedure note(variable seen : inout std_ulogic_vector; flags : std_ulogic_vector);
    end package sticky;

    package body sticky is
      procedure note(variable seen : inout std_ulogic_vector; flags : std_ulogic_vector) is
      begin
        for i in flags'range loop
          if flags(i) = '1' and seen(i) = '0' then
            report lane_name(i) & " overflowed" severity note;
            seen(i) := '1';
          end if;
        end loop;
      end procedure;
    end package body sticky;

    use sticky.all;
    variable seen : std_ulogic_vector(0 to LANES - 1) := (others => '0');
  begin
    if rising_edge(clk) then
      if clr = '1' then
        seen := (others => '0');
      else
        note(seen, overflow);
      end if;
    end if;
  end process watch;
end architecture structure;
