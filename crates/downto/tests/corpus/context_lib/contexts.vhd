context hw_ctx is
  library ieee;
  use ieee.std_logic_1164.all;
  use ieee.numeric_std.all;
end context hw_ctx;

context board_ctx is
  library ctx_lib;
  context ctx_lib.hw_ctx;
  use ctx_lib.bits_pkg.popcount, ctx_lib.bits_pkg.to_gray;
  use ctx_lib.units_pkg.frequency;
end context board_ctx;
