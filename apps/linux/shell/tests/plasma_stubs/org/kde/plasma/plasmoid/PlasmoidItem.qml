import QtQuick

// A stand-in for the real item, with the properties the widget sets.
Item {
  property Component compactRepresentation
  property Component fullRepresentation
  property string toolTipMainText
  property string toolTipSubText
  property bool expanded: false
}
