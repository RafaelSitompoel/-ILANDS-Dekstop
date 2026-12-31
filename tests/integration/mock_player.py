#!/usr/bin/env python3
"""A minimal MPRIS player used only by the integration test. It logs every call."""
import sys
import dbus, dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

ROOT = "org.mpris.MediaPlayer2"
PLAYER = ROOT + ".Player"
LOG = sys.argv[1]


class Player(dbus.service.Object):
    def __init__(self, bus):
        super().__init__(dbus.service.BusName(ROOT + ".itest", bus), "/org/mpris/MediaPlayer2")
        self.status, self.shuffle = "Playing", False

    def log(self, what):
        with open(LOG, "a") as f:
            f.write(what + "\n")

    @dbus.service.method(PLAYER)
    def PlayPause(self):
        self.status = "Paused" if self.status == "Playing" else "Playing"
        self.log("PlayPause")

    @dbus.service.method(PLAYER)
    def Next(self):
        self.log("Next")

    @dbus.service.method(PLAYER)
    def Previous(self):
        self.log("Previous")

    @dbus.service.method(PLAYER, in_signature="ox")
    def SetPosition(self, track, position):
        self.log(f"SetPosition {int(position)}")

    @dbus.service.method(dbus.PROPERTIES_IFACE, in_signature="ss", out_signature="v")
    def Get(self, iface, name):
        return self.GetAll(iface)[name]

    @dbus.service.method(dbus.PROPERTIES_IFACE, in_signature="s", out_signature="a{sv}")
    def GetAll(self, iface):
        meta = dbus.Dictionary({
            "mpris:trackid": dbus.ObjectPath("/itest/1"),
            "mpris:length": dbus.Int64(210_000_000),
            "xesam:title": "Integration Test Song",
            "xesam:artist": dbus.Array(["ILANDS CI"], signature="s"),
        }, signature="sv")
        return {"PlaybackStatus": self.status, "Position": dbus.Int64(126_000_000),
                "Metadata": meta, "Shuffle": dbus.Boolean(self.shuffle)}

    @dbus.service.method(dbus.PROPERTIES_IFACE, in_signature="ssv")
    def Set(self, iface, name, value):
        if name == "Shuffle":
            self.shuffle = bool(value)
            self.log(f"Shuffle {self.shuffle}")


DBusGMainLoop(set_as_default=True)
Player(dbus.SessionBus())
GLib.MainLoop().run()
