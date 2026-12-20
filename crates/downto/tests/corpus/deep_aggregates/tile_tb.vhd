-- Recomputes every frame of the tile engine with independent loops and
-- checks the constants, aggregate targets and slice aggregates directly.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

library agg_lib;
use agg_lib.agg_types_pkg.all;

entity tile_tb is
  generic (
    MATRIX_SEL : natural  := 2;
    ALT        : natural  := 0;
    TILES      : positive := 12);
end entity tile_tb;

architecture sim of tile_tb is
  constant PERIOD : time := 10 ns;

  function choose_lanes return lane_cfg_array_t is
  begin
    if ALT = 0 then
      return DEFAULT_LANES;
    end if;
    return ALT_LANES;
  end function choose_lanes;

  constant LANES : lane_cfg_array_t(0 to 3) := choose_lanes;

  type pair_t is record
    first  : natural;
    second : byte_t;
  end record pair_t;

  signal clk         : std_ulogic := '0';
  signal start       : std_ulogic := '0';
  signal tile_in     : tile_t     := ZERO_TILE;
  signal frame_index : natural range 0 to 255 := 0;
  signal frame       : frame_t;
  signal valid       : std_ulogic;
  signal done        : boolean    := false;

  function make_tile (seed : natural) return tile_t is
    variable t : tile_t;
  begin
    for r in t'range loop
      for c in t(r)'range loop
        t(r)(c) := ((seed + 1) * (r + 1) * (c + 3) + 7 * seed) mod 23 - 11;
      end loop;
    end loop;
    return t;
  end function make_tile;

  -- Independent model: the matrix product and lane filter written out.
  function expected_frame (t : tile_t; index : natural) return frame_t is
    constant M     : mat4_t := MATRICES(MATRIX_SEL);
    variable f     : frame_t;
    variable p     : integer;
    variable y     : integer;
    variable sum   : natural := 0;
    variable bytes : byte_array_t(0 to 19);
  begin
    f.header := (0 => x"A5", 3 => x"5A",
                 1 => std_ulogic_vector(to_unsigned(index, 8)),
                 2 => std_ulogic_vector(to_unsigned(MATRIX_SEL, 8)));
    for r in 0 to 3 loop
      for c in 0 to 3 loop
        y := 0;
        if LANES(r).enable then
          for k in 0 to c loop
            p := M(r, 0) * t(0)(c - k) + M(r, 1) * t(1)(c - k)
                 + M(r, 2) * t(2)(c - k) + M(r, 3) * t(3)(c - k);
            y := y + LANES(r).taps(k) * p;
          end loop;
          y := LANES(r).gain * y;
        end if;
        if y > 127 then
          y := 127;
        elsif y < -128 then
          y := -128;
        end if;
        f.payload(r * 4 + c) := std_ulogic_vector(to_signed(y, 8));
      end loop;
    end loop;
    bytes := f.header & f.payload;
    for i in bytes'range loop
      sum := (sum + (i + 1) * to_integer(unsigned(bytes(i)))) mod 65536;
    end loop;
    f.check := std_ulogic_vector(to_unsigned(sum, 16));
    return f;
  end function expected_frame;
begin
  clk <= not clk after PERIOD / 2 when not done;

  dut : entity agg_lib.tile_engine
    generic map (MATRIX_SEL => MATRIX_SEL, LANES => LANES)
    port map (
      clk => clk, start => start, tile_in => tile_in, frame_index => frame_index,
      frame => frame, valid => valid);

  stimulus : process is
    variable want   : frame_t;
    variable hi, lo : byte_t;
    variable pair   : pair_t;
    variable n      : natural;
    variable b      : byte_t;
    variable word   : std_ulogic_vector(15 downto 0);
    variable twice  : byte_array_t(0 to 7);
  begin
    -- Constants built from nested aggregates.
    assert IDENTITY(2, 2) = 1 and IDENTITY(2, 3) = 0 and IDENTITY'length(1) = 4
      report "identity" severity failure;
    assert SPARSE(3, 1) = 2 and SPARSE(3, 2) = 0 and SPARSE(1, 0) = -1
      report "sparse" severity failure;
    assert HADAMARD(1, 3) = -1 and HADAMARD(3, 3) = 1 report "hadamard" severity failure;
    assert MATRICES(1) = ROTATE report "matrix list" severity failure;
    assert DEFAULT_LANES(2).name = "mid " and DEFAULT_LANES(1).taps = (5, 0, 0, 0)
      and not DEFAULT_LANES(3).enable
      report "default lanes" severity failure;
    assert ALT_LANES(3).taps = DEFAULT_LANES(0).taps and ALT_LANES(3).name = DEFAULT_LANES(0).name
      and ALT_LANES(1).taps = (1, 0, 1, 0) and ALT_LANES(0).taps(1) = -1
      report "alternative lanes" severity failure;

    -- Aggregates as targets.
    word     := x"C3A5";
    (hi, lo) := word;
    assert hi = x"C3" and lo = x"A5" report "word split" severity failure;
    pair     := (first => 9, second => x"7E");
    (n, b)   := pair;
    assert n = 9 and b = x"7E" report "record split" severity failure;
    twice    := (0 to 3 => header_for(1, 2), 4 to 7 => header_for(3, 0));
    assert twice(5) = x"03" and twice(2) = x"02" and twice(7) = x"5A"
      report "slice choices" severity failure;
    assert checksum((x"01", x"02")) = x"0005" report "checksum" severity failure;

    for t in 0 to TILES - 1 loop
      wait until falling_edge(clk);
      tile_in     <= make_tile(t);
      frame_index <= t;
      start       <= '1';
      wait until falling_edge(clk);
      start <= '0';
      assert valid = '1' report "no frame" severity failure;
      want := expected_frame(make_tile(t), t);
      for i in want.payload'range loop
        assert frame.payload(i) = want.payload(i)
          report "tile " & natural'image(t) & " byte " & natural'image(i) & ": "
                 & to_hstring(frame.payload(i)) & ", expected " & to_hstring(want.payload(i))
          severity failure;
      end loop;
      assert frame.header = want.header report "header" severity failure;
      (hi, lo) := frame.check;
      assert hi & lo = want.check
        report "check " & to_hstring(frame.check) & ", expected " & to_hstring(want.check)
        severity failure;
      assert frame = want report "frame record differs" severity failure;
    end loop;
    report "deep_aggregates: PASS";
    done <= true;
    std.env.finish;
  end process stimulus;
end architecture sim;
