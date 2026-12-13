"""Create a personal, ready-to-read local backup. Do not publish this archive."""
from release import build

if __name__ == '__main__':
    build(personal=True)
