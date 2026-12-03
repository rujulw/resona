import argparse

from resona_insights import __version__


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(prog="resona-insights")
    parser.add_argument("--version", action="version", version=f"%(prog)s {__version__}")
    parser.parse_args(argv)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
