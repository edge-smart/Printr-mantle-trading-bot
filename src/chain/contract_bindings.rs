use ethers::contract::abigen;

abigen!(
    FluxionRouter,
    "./abi/FluxionRouter.json",
);

abigen!(
    ERC20,
    r"[
        function approve(address spender, uint256 amount) external returns (bool)
        function allowance(address owner, address spender) external view returns (uint256)
        function balanceOf(address account) external view returns (uint256)
        function name() external view returns (string)
        function symbol() external view returns (string)
        function decimals() external view returns (uint8)
        function totalSupply() external view returns (uint256)
    ]",
);

abigen!(
    WMNT,
    r"[
        function withdraw(uint256 wad) external
        function balanceOf(address account) external view returns (uint256)
    ]",
);
