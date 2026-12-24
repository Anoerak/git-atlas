import QtQuick

// Runs nothing: the commands the widget asks for are printed, for the test to read.
QtObject {
  property string engine
  property var connectedSources: []
  property int interval
  signal newData(string source, var data)
  function connectSource(source) { console.log("RUN " + source) }
  function disconnectSource(source) {}
}
