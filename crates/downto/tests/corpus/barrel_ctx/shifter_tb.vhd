library alu_lib;
context alu_lib.alu_ctx;

entity shifter_tb is
  generic (WIDTH : positive := 32);
end entity shifter_tb;

architecture sim of shifter_tb is
  type vector_list is array (natural range <>) of std_ulogic_vector(31 downto 0);
  constant PATTERNS : vector_list := (
    32X"8000_0001",
    32SX"F0",
    32UO"17_7777",
    32D"1024",
    32B"1010_0101",
    32SB"1100",
    X"DEAD_BEEF"
  );

  signal \op-code\ : std_ulogic_vector(2 downto 0) := 3B"000";
  signal value     : std_ulogic_vector(WIDTH - 1 downto 0) := (others => '0');
  signal amount    : unsigned(log2_ceil(WIDTH) - 1 downto 0) := (others => '0');
  signal result    : std_ulogic_vector(WIDTH - 1 downto 0);
begin
  dut : entity alu_lib.barrel_shifter
    generic map (WIDTH => WIDTH)
    port map (\op-code\ => \op-code\, value => value, amount => amount, result => result);

  check : process is
    variable expected : bit_vector(WIDTH - 1 downto 0);
    variable errors   : natural := 0;
  begin
    for p in PATTERNS'range loop
      for op in shift_op loop
        for n in 0 to WIDTH - 1 loop
          \op-code\ <= OPCODE(op);
          value     <= std_ulogic_vector(resize(unsigned(PATTERNS(p)), WIDTH));
          amount    <= to_unsigned(n, amount'length);
          wait for 1 ns;
          expected := model(op, to_bitvector(value), n);
          if to_bitvector(result) /= expected then
            errors := errors + 1;
            report shift_op'image(op) & " by " & integer'image(n) & " of " & to_hstring(value)
              & " gave " & to_hstring(result) & ", expected " & to_hstring(expected)
              severity error;
          end if;
        end loop;
      end loop;
    end loop;
    assert errors = 0 report integer'image(errors) & " mismatches" severity failure;
    assert \all-ones\(WIDTH - 1 downto 0) = not \all-zero\(WIDTH - 1 downto 0) severity failure;
    std.env.finish;
  end process check;
end architecture sim;
